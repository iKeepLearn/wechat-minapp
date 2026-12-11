use super::provider::TokenProvider;
use super::store::TokenStore;
use super::token::{Clock, SystemClock, TokenPolicy, TokenSnapshot, is_token_valid_at};
use crate::{Error, Result};
use async_lock::Mutex;
use jiff::{SignedDuration, Timestamp};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Clone)]
struct FailureRecord {
    message: String,
    until: Timestamp,
}

struct ManagerState {
    current: Option<TokenSnapshot>,
    next_generation: u64,
    recent_failure: Option<FailureRecord>,
    consecutive_failures: u32,
}

pub struct TokenManager {
    provider: Arc<dyn TokenProvider>,
    store: Arc<dyn TokenStore>,
    policy: TokenPolicy,
    clock: Arc<dyn Clock>,
    default_force_refresh: bool,
    state: RwLock<ManagerState>,
    refresh_lock: Mutex<()>,
}

impl TokenManager {
    pub fn new(
        provider: Arc<dyn TokenProvider>,
        store: Arc<dyn TokenStore>,
        policy: TokenPolicy,
    ) -> Self {
        Self::with_options(provider, store, policy, Arc::new(SystemClock), false)
    }

    pub fn with_options(
        provider: Arc<dyn TokenProvider>,
        store: Arc<dyn TokenStore>,
        policy: TokenPolicy,
        clock: Arc<dyn Clock>,
        default_force_refresh: bool,
    ) -> Self {
        Self {
            provider,
            store,
            policy,
            clock,
            default_force_refresh,
            state: RwLock::new(ManagerState {
                current: None,
                next_generation: 1,
                recent_failure: None,
                consecutive_failures: 0,
            }),
            refresh_lock: Mutex::new(()),
        }
    }

    fn read_state(&self) -> RwLockReadGuard<'_, ManagerState> {
        self.state.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write_state(&self) -> RwLockWriteGuard<'_, ManagerState> {
        self.state.write().unwrap_or_else(|e| e.into_inner())
    }

    fn read_valid_snapshot(&self) -> Option<TokenSnapshot> {
        let now = self.clock.now();
        let guard = self.read_state();
        guard
            .current
            .as_ref()
            .filter(|snap| is_token_valid_at(&snap.token, self.policy.refresh_before, now))
            .cloned()
    }

    fn read_current_snapshot(&self) -> Option<TokenSnapshot> {
        let guard = self.read_state();
        guard.current.clone()
    }

    fn check_active_failure(&self) -> Option<String> {
        let now = self.clock.now();
        let guard = self.read_state();
        guard.recent_failure.as_ref().and_then(|f| {
            if now < f.until {
                Some(f.message.clone())
            } else {
                None
            }
        })
    }

    fn compute_backoff_duration(&self, streak: u32) -> SignedDuration {
        let shift = streak.saturating_sub(1).min(16);
        let factor = 1i128 << shift;
        let base_ns = self
            .policy
            .failure_cooldown
            .as_nanos()
            .saturating_mul(factor);
        let max_ns = self.policy.max_failure_cooldown.as_nanos();
        let clamped_ns = base_ns.min(max_ns).max(0) as i64;
        SignedDuration::from_nanos(clamped_ns)
    }

    fn record_failure(&self, err_msg: String) {
        let now = self.clock.now();
        let mut guard = self.write_state();
        guard.consecutive_failures = guard.consecutive_failures.saturating_add(1);
        let backoff = self.compute_backoff_duration(guard.consecutive_failures);
        let until = now.checked_add(backoff).unwrap_or(Timestamp::MAX);
        guard.recent_failure = Some(FailureRecord {
            message: err_msg,
            until,
        });
    }

    fn clear_failure_and_store(&self, token: super::token::AccessToken) -> TokenSnapshot {
        let mut guard = self.write_state();
        let generation = guard.next_generation;
        guard.next_generation += 1;
        guard.recent_failure = None;
        guard.consecutive_failures = 0;

        let snapshot = TokenSnapshot { token, generation };
        guard.current = Some(snapshot.clone());
        snapshot
    }

    async fn perform_refresh(&self, explicit_force_refresh: bool) -> Result<TokenSnapshot> {
        if let Some(msg) = self.check_active_failure() {
            return Err(Error::InternalServer(format!(
                "token refresh in cooldown after failure: {msg}"
            )));
        }

        if let Some(stored) = self.store.load().await? {
            let mut guard = self.write_state();
            let should_adopt = match &guard.current {
                None => true,
                Some(curr) => stored.generation > curr.generation,
            };
            if should_adopt {
                if stored.generation >= guard.next_generation {
                    guard.next_generation = stored.generation + 1;
                }
                guard.current = Some(stored.clone());
            }
        }

        if !explicit_force_refresh
            && let Some(valid) = self.read_valid_snapshot()
        {
            return Ok(valid);
        }

        let provider_force = explicit_force_refresh || self.default_force_refresh;
        match self.provider.fetch_token(provider_force).await {
            Ok(new_token) => {
                let snapshot = self.clear_failure_and_store(new_token);
                let _ = self.store.save_if_newer(snapshot.clone()).await?;
                Ok(snapshot)
            }
            Err(err) => {
                self.record_failure(err.to_string());
                Err(err)
            }
        }
    }

    pub async fn token(&self) -> Result<TokenSnapshot> {
        if let Some(snap) = self.read_valid_snapshot() {
            return Ok(snap);
        }

        let _guard = self.refresh_lock.lock().await;

        if let Some(snap) = self.read_valid_snapshot() {
            return Ok(snap);
        }

        self.perform_refresh(false).await
    }

    pub async fn refresh_token(&self) -> Result<TokenSnapshot> {
        let _guard = self.refresh_lock.lock().await;
        self.perform_refresh(true).await
    }

    pub async fn refresh_if_unchanged(&self, observed_generation: u64) -> Result<TokenSnapshot> {
        if let Some(curr) = self.read_current_snapshot()
            && curr.generation != observed_generation
        {
            return Ok(curr);
        }

        let _guard = self.refresh_lock.lock().await;

        if let Some(curr) = self.read_current_snapshot()
            && curr.generation != observed_generation
        {
            return Ok(curr);
        }

        self.perform_refresh(true).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::store::MemoryTokenStore;
    use crate::client::token::AccessToken;
    use async_trait::async_trait;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    struct ManualClock {
        now: RwLock<Timestamp>,
    }

    impl ManualClock {
        fn new(start: Timestamp) -> Self {
            Self {
                now: RwLock::new(start),
            }
        }

        fn advance(&self, delta: SignedDuration) {
            let mut guard = self.now.write().unwrap();
            *guard = guard.checked_add(delta).unwrap();
        }
    }

    impl Clock for ManualClock {
        fn now(&self) -> Timestamp {
            *self.now.read().unwrap()
        }
    }

    struct MockProvider {
        calls: AtomicUsize,
        fail_next: AtomicBool,
        clock: Arc<ManualClock>,
        prefix: String,
    }

    impl MockProvider {
        fn new(prefix: &str, clock: Arc<ManualClock>) -> Self {
            Self {
                calls: AtomicUsize::new(0),
                fail_next: AtomicBool::new(false),
                clock,
                prefix: prefix.to_string(),
            }
        }
    }

    #[async_trait]
    impl TokenProvider for MockProvider {
        async fn fetch_token(&self, _force_refresh: bool) -> Result<AccessToken> {
            let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            futures_lite::future::yield_now().await;

            if self.fail_next.swap(false, Ordering::SeqCst) {
                return Err(Error::InvalidCredential("simulated failure".to_string()));
            }

            let expires_at = self
                .clock
                .now()
                .checked_add(SignedDuration::from_hours(2))
                .expect("valid expiry");
            Ok(AccessToken::new(
                format!("{}_{}", self.prefix, n),
                expires_at,
            ))
        }
    }

    async fn join_all<T>(futs: Vec<impl std::future::Future<Output = T>>) -> Vec<T> {
        let mut out = Vec::with_capacity(futs.len());
        for fut in futs {
            out.push(fut.await);
        }
        out
    }

    #[test]
    fn test_concurrent_token_and_40001_refresh_single_flight() {
        futures_lite::future::block_on(async {
            let clock = Arc::new(ManualClock::new(Timestamp::now()));
            let provider = Arc::new(MockProvider::new("tok", clock.clone()));
            let store = Arc::new(MemoryTokenStore::new());
            let manager = Arc::new(TokenManager::with_options(
                provider.clone(),
                store,
                TokenPolicy::default(),
                clock.clone(),
                false,
            ));

            let mut futs = Vec::new();
            for _ in 0..20 {
                let m = manager.clone();
                futs.push(async move { m.token().await });
            }
            let results = join_all(futs).await;
            assert_eq!(provider.calls.load(Ordering::SeqCst), 1);
            let gen1 = results[0].as_ref().unwrap().generation;
            assert_eq!(gen1, 1);

            clock.advance(SignedDuration::from_mins(116));
            let refreshed = manager.token().await.unwrap();
            assert_eq!(refreshed.generation, 2);
            assert_eq!(provider.calls.load(Ordering::SeqCst), 2);

            let mut retry_futs = Vec::new();
            for _ in 0..20 {
                let m = manager.clone();
                retry_futs.push(async move { m.refresh_if_unchanged(2).await });
            }
            let retry_results = join_all(retry_futs).await;
            assert_eq!(provider.calls.load(Ordering::SeqCst), 3);
            assert!(retry_results.iter().all(|r| r.as_ref().unwrap().generation == 3));
        });
    }

    #[test]
    fn test_exponential_backoff_and_recovery_with_manual_clock() {
        futures_lite::future::block_on(async {
            let clock = Arc::new(ManualClock::new(Timestamp::now()));
            let provider = Arc::new(MockProvider::new("tok", clock.clone()));
            let store = Arc::new(MemoryTokenStore::new());
            let policy = TokenPolicy {
                refresh_before: SignedDuration::from_mins(5),
                failure_cooldown: SignedDuration::from_millis(100),
                max_failure_cooldown: SignedDuration::from_millis(500),
            };
            let manager = TokenManager::with_options(
                provider.clone(),
                store,
                policy,
                clock.clone(),
                false,
            );

            provider.fail_next.store(true, Ordering::SeqCst);
            assert!(matches!(
                manager.token().await.unwrap_err(),
                Error::InvalidCredential(_)
            ));

            clock.advance(SignedDuration::from_millis(50));
            assert!(matches!(
                manager.token().await.unwrap_err(),
                Error::InternalServer(_)
            ));
            assert_eq!(provider.calls.load(Ordering::SeqCst), 1);

            clock.advance(SignedDuration::from_millis(60));
            provider.fail_next.store(true, Ordering::SeqCst);
            assert!(matches!(
                manager.token().await.unwrap_err(),
                Error::InvalidCredential(_)
            ));
            assert_eq!(provider.calls.load(Ordering::SeqCst), 2);

            clock.advance(SignedDuration::from_millis(150));
            assert!(matches!(
                manager.token().await.unwrap_err(),
                Error::InternalServer(_)
            ));

            clock.advance(SignedDuration::from_millis(60));
            let ok = manager.token().await.unwrap();
            assert_eq!(ok.token.value, "tok_3");
            assert_eq!(provider.calls.load(Ordering::SeqCst), 3);
        });
    }
}
