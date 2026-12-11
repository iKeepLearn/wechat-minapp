pub mod manager;
pub mod provider;
pub mod store;
pub mod token;

pub use manager::TokenManager;
pub use provider::{NonStableTokenProvider, StableTokenProvider, TokenProvider};
pub use store::{MemoryTokenStore, TokenStore};
pub use token::{AccessToken, Clock, SystemClock, TokenPolicy, TokenSnapshot};

use crate::utils::{ResponseExt, build_request};
use crate::{Error, Result};
use async_trait::async_trait;
use http::{HeaderMap, Method, Request, Response};
#[cfg(feature = "reqwest-client")]
use reqwest::Request as ReqwestRequest;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{fmt, sync::Arc, time::Duration};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Stable { force_refresh: bool },
    NonStable,
}

impl Default for TokenKind {
    fn default() -> Self {
        TokenKind::Stable {
            force_refresh: false,
        }
    }
}

#[derive(Clone)]
pub struct AppConfig {
    pub app_id: String,
    pub secret: String,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("app_id", &self.app_id)
            .field("secret", &"********")
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct WechatCoreConfig {
    pub app_config: AppConfig,
    pub token_kind: TokenKind,
    pub timeout: Option<Duration>,
    pub token_policy: TokenPolicy,
}

impl WechatCoreConfig {
    pub fn new(app_id: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            app_config: AppConfig {
                app_id: app_id.into(),
                secret: secret.into(),
            },
            token_kind: TokenKind::default(),
            timeout: Some(Duration::from_secs(10)),
            token_policy: TokenPolicy::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuthedRequestSpec {
    pub uri: String,
    pub method: Method,
    pub headers: Option<HeaderMap>,
    pub query: Option<Value>,
    pub body: Option<Value>,
}

impl AuthedRequestSpec {
    pub fn new(uri: impl Into<String>, method: Method) -> Self {
        Self {
            uri: uri.into(),
            method,
            headers: None,
            query: None,
            body: None,
        }
    }

    pub fn with_headers(mut self, headers: HeaderMap) -> Self {
        self.headers = Some(headers);
        self
    }

    pub fn with_query(mut self, query: Value) -> Self {
        self.query = Some(query);
        self
    }

    pub fn with_body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    fn build_with_token(&self, token: &str) -> Result<Request<Vec<u8>>> {
        let authed_uri = append_access_token_query(&self.uri, token)?;
        build_request(
            &authed_uri,
            self.method.clone(),
            self.headers.clone(),
            self.query.clone(),
            self.body.clone(),
        )
    }
}

pub struct WechatCore {
    pub client: Arc<dyn HttpClient>,
    pub token_manager: Arc<TokenManager>,
    app_config: AppConfig,
}

impl fmt::Debug for WechatCore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WechatCore")
            .field("app_id", &self.app_config.app_id)
            .field("client", &"Arc<dyn HttpClient>")
            .field("token_manager", &"Arc<TokenManager>")
            .finish()
    }
}

impl Clone for WechatCore {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            token_manager: self.token_manager.clone(),
            app_config: self.app_config.clone(),
        }
    }
}

impl WechatCore {
    pub fn builder(app_id: impl Into<String>, secret: impl Into<String>) -> WechatCoreBuilder {
        WechatCoreBuilder::new(app_id, secret)
    }

    pub fn new(app_id: &str, secret: &str) -> Self {
        Self::builder(app_id, secret)
            .build()
            .expect("default WechatCore configuration should be valid")
    }

    pub fn custom(
        app_id: impl Into<String>,
        secret: impl Into<String>,
        http_client: Arc<dyn HttpClient>,
        provider: Arc<dyn TokenProvider>,
        store: Arc<dyn TokenStore>,
        policy: TokenPolicy,
    ) -> Self {
        Self {
            client: http_client,
            token_manager: Arc::new(TokenManager::new(provider, store, policy)),
            app_config: AppConfig {
                app_id: app_id.into(),
                secret: secret.into(),
            },
        }
    }

    pub fn app_config(&self) -> AppConfig {
        self.app_config.clone()
    }

    pub async fn token_snapshot(&self) -> Result<TokenSnapshot> {
        self.token_manager.token().await
    }

    pub async fn token(&self) -> Result<String> {
        let snap = self.token_manager.token().await?;
        Ok(snap.token.value)
    }

    pub async fn refresh_token(&self) -> Result<TokenSnapshot> {
        self.token_manager.refresh_token().await
    }

    pub async fn execute_authed<F>(&self, mut build_with_token: F) -> Result<Response<Vec<u8>>>
    where
        F: FnMut(&str) -> Result<Request<Vec<u8>>>,
    {
        let mut snapshot = self.token_manager.token().await?;
        let req = build_with_token(&snapshot.token.value)?;
        let res = self.client.execute(req).await?;

        if !res.status().is_success() {
            return Ok(res);
        }

        if is_invalid_credential_body(res.body()) {
            snapshot = self
                .token_manager
                .refresh_if_unchanged(snapshot.generation)
                .await?;
            let retry_req = build_with_token(&snapshot.token.value)?;
            return self.client.execute(retry_req).await;
        }

        Ok(res)
    }

    pub async fn request_json<F, T>(&self, mut build_with_token: F) -> Result<T>
    where
        F: FnMut(&str) -> Result<Request<Vec<u8>>>,
        T: DeserializeOwned + fmt::Debug,
    {
        let mut snapshot = self.token_manager.token().await?;
        let req = build_with_token(&snapshot.token.value)?;
        let resp = self.client.execute(req).await?;

        match resp.to_json::<T>() {
            Ok(data) => Ok(data),
            Err(Error::InvalidCredential(_)) => {
                snapshot = self
                    .token_manager
                    .refresh_if_unchanged(snapshot.generation)
                    .await?;
                let retry_req = build_with_token(&snapshot.token.value)?;
                let retry_resp = self.client.execute(retry_req).await?;
                retry_resp.to_json::<T>()
            }
            Err(other_err) => Err(other_err),
        }
    }

    pub async fn request_authed_json<T>(&self, spec: &AuthedRequestSpec) -> Result<T>
    where
        T: DeserializeOwned + fmt::Debug,
    {
        self.request_json(|token| spec.build_with_token(token))
            .await
    }
}

fn is_invalid_credential_body(body: &[u8]) -> bool {
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(body) else {
        return false;
    };
    val.get("errcode").and_then(|v| v.as_i64()) == Some(40001)
}

pub fn append_access_token_query(uri: &str, access_token: &str) -> Result<String> {
    let mut url = Url::parse(uri)?;
    let existing: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(k, _)| k != "access_token")
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    url.query_pairs_mut().clear();
    {
        let mut pairs = url.query_pairs_mut();
        for (k, v) in existing {
            pairs.append_pair(&k, &v);
        }
        pairs.append_pair("access_token", access_token);
    }
    Ok(url.to_string())
}

pub struct WechatCoreBuilder {
    config: WechatCoreConfig,
    http_client: Option<Arc<dyn HttpClient>>,
    provider: Option<Arc<dyn TokenProvider>>,
    store: Option<Arc<dyn TokenStore>>,
    clock: Option<Arc<dyn Clock>>,
}

impl fmt::Debug for WechatCoreBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WechatCoreBuilder")
            .field("config", &self.config)
            .field("has_custom_http_client", &self.http_client.is_some())
            .field("has_custom_provider", &self.provider.is_some())
            .field("has_custom_store", &self.store.is_some())
            .field("has_custom_clock", &self.clock.is_some())
            .finish()
    }
}

impl WechatCoreBuilder {
    pub fn new(app_id: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            config: WechatCoreConfig::new(app_id, secret),
            http_client: None,
            provider: None,
            store: None,
            clock: None,
        }
    }

    pub fn token_kind(mut self, token_kind: TokenKind) -> Self {
        self.config.token_kind = token_kind;
        self
    }

    pub fn timeout(mut self, timeout: Option<Duration>) -> Self {
        self.config.timeout = timeout;
        self
    }

    pub fn token_policy(mut self, policy: TokenPolicy) -> Self {
        self.config.token_policy = policy;
        self
    }

    pub fn http_client(mut self, client: Arc<dyn HttpClient>) -> Self {
        self.http_client = Some(client);
        self
    }

    pub fn token_provider(mut self, provider: Arc<dyn TokenProvider>) -> Self {
        self.provider = Some(provider);
        self
    }

    pub fn token_store(mut self, store: Arc<dyn TokenStore>) -> Self {
        self.store = Some(store);
        self
    }

    pub fn clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = Some(clock);
        self
    }

    pub fn build(self) -> Result<WechatCore> {
        let http_client: Arc<dyn HttpClient> = match self.http_client {
            Some(c) => c,
            None => {
                #[cfg(feature = "reqwest-client")]
                {
                    Arc::new(ReqwestHttpClient::with_timeout(self.config.timeout)?)
                }
                #[cfg(not(feature = "reqwest-client"))]
                {
                    return Err(Error::InvalidParameter(
                        "no http_client provided and `reqwest-client` feature is disabled"
                            .to_string(),
                    ));
                }
            }
        };

        let (provider, default_force_refresh): (Arc<dyn TokenProvider>, bool) = match self.provider
        {
            Some(p) => {
                let force = matches!(
                    self.config.token_kind,
                    TokenKind::Stable {
                        force_refresh: true
                    }
                );
                (p, force)
            }
            None => match self.config.token_kind {
                TokenKind::Stable { force_refresh } => (
                    Arc::new(StableTokenProvider::new(
                        &self.config.app_config.app_id,
                        &self.config.app_config.secret,
                        http_client.clone(),
                    )),
                    force_refresh,
                ),
                TokenKind::NonStable => (
                    Arc::new(NonStableTokenProvider::new(
                        &self.config.app_config.app_id,
                        &self.config.app_config.secret,
                        http_client.clone(),
                    )),
                    false,
                ),
            },
        };

        let store: Arc<dyn TokenStore> = match self.store {
            Some(s) => s,
            None => Arc::new(MemoryTokenStore::new()),
        };

        let clock: Arc<dyn Clock> = self.clock.unwrap_or_else(|| Arc::new(SystemClock));

        let token_manager = Arc::new(TokenManager::with_options(
            provider,
            store,
            self.config.token_policy,
            clock,
            default_force_refresh,
        ));

        Ok(WechatCore {
            client: http_client,
            token_manager,
            app_config: self.config.app_config,
        })
    }
}

#[async_trait]
pub trait HttpClient: Send + Sync {
    async fn execute(&self, request: Request<Vec<u8>>) -> Result<Response<Vec<u8>>>;
}

#[cfg(feature = "reqwest-client")]
#[derive(Default, Clone)]
pub struct ReqwestHttpClient {
    pub client: Arc<reqwest::Client>,
}

#[cfg(feature = "reqwest-client")]
impl ReqwestHttpClient {
    pub fn new() -> Self {
        Self::with_timeout(Some(Duration::from_secs(10)))
            .expect("default ReqwestHttpClient should build")
    }

    pub fn with_timeout(timeout: Option<Duration>) -> Result<Self> {
        let mut builder = reqwest::Client::builder();
        if let Some(d) = timeout {
            builder = builder.timeout(d);
        }
        Ok(ReqwestHttpClient {
            client: Arc::new(builder.build()?),
        })
    }
}

#[cfg(feature = "reqwest-client")]
#[async_trait]
impl HttpClient for ReqwestHttpClient {
    async fn execute(&self, req: Request<Vec<u8>>) -> Result<Response<Vec<u8>>> {
        let reqwest_req: ReqwestRequest = req.try_into()?;
        let reqwest_res = self.client.execute(reqwest_req).await?;

        let status = reqwest_res.status();
        let version = reqwest_res.version();
        let headers = reqwest_res.headers().clone();
        let body = reqwest_res.bytes().await?.to_vec();

        let mut http_res_builder = Response::builder().status(status).version(version);
        if let Some(headers_map) = http_res_builder.headers_mut() {
            headers_map.extend(headers);
        }
        Ok(http_res_builder.body(body)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::{Method, StatusCode};
    use jiff::{SignedDuration, Timestamp};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TestTokenProvider {
        token_calls: AtomicUsize,
    }

    impl TestTokenProvider {
        fn new() -> Self {
            Self {
                token_calls: AtomicUsize::new(0),
            }
        }
    }

    #[async_trait]
    impl TokenProvider for TestTokenProvider {
        async fn fetch_token(&self, _force_refresh: bool) -> Result<AccessToken> {
            let idx = self.token_calls.fetch_add(1, Ordering::SeqCst) + 1;
            futures_lite::future::yield_now().await;
            let expires_at = Timestamp::now()
                .checked_add(SignedDuration::from_hours(2))
                .expect("valid expiry");
            Ok(AccessToken::new(format!("token_v{idx}"), expires_at))
        }
    }

    struct MockWechatApiClient {
        api_calls: AtomicUsize,
        fail_v2_too: bool,
    }

    impl MockWechatApiClient {
        fn new(fail_v2_too: bool) -> Self {
            Self {
                api_calls: AtomicUsize::new(0),
                fail_v2_too,
            }
        }
    }

    #[async_trait]
    impl HttpClient for MockWechatApiClient {
        async fn execute(&self, req: Request<Vec<u8>>) -> Result<Response<Vec<u8>>> {
            self.api_calls.fetch_add(1, Ordering::SeqCst);
            futures_lite::future::yield_now().await;

            let uri = req.uri().to_string();
            let parsed = Url::parse(&uri).expect("valid request uri");
            let token_val = parsed
                .query_pairs()
                .find(|(k, _)| k == "access_token")
                .map(|(_, v)| v.into_owned())
                .unwrap_or_default();

            let payload = if token_val == "token_v1" {
                serde_json::json!({
                    "errcode": 40001,
                    "errmsg": "invalid credential"
                })
            } else if token_val == "token_v2" && !self.fail_v2_too {
                serde_json::json!({
                    "msgid": 9001
                })
            } else {
                serde_json::json!({
                    "errcode": 40001,
                    "errmsg": "still invalid"
                })
            };

            let body = serde_json::to_vec(&payload).expect("serialize json");
            Ok(Response::builder()
                .status(StatusCode::OK)
                .body(body)
                .expect("build response"))
        }
    }

    #[derive(Debug, serde::Deserialize, PartialEq, Eq)]
    struct DummyMsgResp {
        msgid: i64,
    }

    async fn join_all<F: std::future::Future>(futs: Vec<F>) -> Vec<F::Output> {
        use std::pin::Pin;
        use std::task::{Context, Poll, Waker};

        #[allow(clippy::type_complexity)]
        let mut pinned: Vec<(Pin<Box<F>>, Option<F::Output>)> =
            futs.into_iter().map(|f| (Box::pin(f), None)).collect();
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);

        loop {
            let mut all_done = true;
            for (fut, slot) in &mut pinned {
                if slot.is_none() {
                    match fut.as_mut().poll(&mut cx) {
                        Poll::Ready(val) => *slot = Some(val),
                        Poll::Pending => all_done = false,
                    }
                }
            }
            if all_done {
                return pinned
                    .into_iter()
                    .map(|(_, slot)| slot.expect("completed future"))
                    .collect();
            }
        }
    }

    #[test]
    fn test_app_config_debug_redacts_secret() {
        let cfg = AppConfig {
            app_id: "wx123".to_string(),
            secret: "super_secret_value".to_string(),
        };
        let debug_str = format!("{cfg:?}");
        assert!(debug_str.contains("wx123"));
        assert!(!debug_str.contains("super_secret_value"));
        assert!(debug_str.contains("********"));
    }

    #[test]
    fn test_append_access_token_query_replaces_existing() {
        let u1 =
            append_access_token_query("https://api.weixin.qq.com/cgi-bin/test", "abc").unwrap();
        let p1 = Url::parse(&u1).unwrap();
        assert_eq!(
            p1.query_pairs().collect::<Vec<_>>(),
            vec![("access_token".into(), "abc".into())]
        );

        let u2 = append_access_token_query(
            "https://api.weixin.qq.com/cgi-bin/test?foo=bar&access_token=old",
            "xyz",
        )
        .unwrap();
        let p2 = Url::parse(&u2).unwrap();
        let pairs: Vec<(String, String)> = p2
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("foo".to_string(), "bar".to_string()),
                ("access_token".to_string(), "xyz".to_string()),
            ]
        );
    }

    #[test]
    fn test_concurrent_40001_coalesces_refresh_and_retries_once() {
        futures_lite::future::block_on(async {
            let provider = Arc::new(TestTokenProvider::new());
            let store = Arc::new(MemoryTokenStore::new());
            let api_client = Arc::new(MockWechatApiClient::new(false));

            let core = WechatCore::custom(
                "wx_test_app",
                "wx_test_secret",
                api_client.clone(),
                provider.clone(),
                store,
                TokenPolicy::default(),
            );

            let spec = AuthedRequestSpec::new(
                "https://api.weixin.qq.com/cgi-bin/message/subscribe/send",
                Method::POST,
            )
            .with_body(serde_json::json!({"touser": "openid_1"}));

            let concurrency = 10;
            let mut futs = Vec::with_capacity(concurrency);
            for _ in 0..concurrency {
                let c = core.clone();
                let s = spec.clone();
                futs.push(async move { c.request_authed_json::<DummyMsgResp>(&s).await });
            }

            let results = join_all(futs).await;

            for res in &results {
                assert_eq!(res.as_ref().unwrap(), &DummyMsgResp { msgid: 9001 });
            }

            assert_eq!(provider.token_calls.load(Ordering::SeqCst), 2);
            assert_eq!(api_client.api_calls.load(Ordering::SeqCst), concurrency * 2);
        });
    }

    #[test]
    fn test_40001_retries_at_most_once_on_persistent_failure() {
        futures_lite::future::block_on(async {
            let provider = Arc::new(TestTokenProvider::new());
            let store = Arc::new(MemoryTokenStore::new());
            let api_client = Arc::new(MockWechatApiClient::new(true));

            let core = WechatCore::custom(
                "wx_test_app",
                "wx_test_secret",
                api_client.clone(),
                provider.clone(),
                store,
                TokenPolicy::default(),
            );

            let spec = AuthedRequestSpec::new(
                "https://api.weixin.qq.com/cgi-bin/message/subscribe/send",
                Method::POST,
            );

            let err = core
                .request_authed_json::<DummyMsgResp>(&spec)
                .await
                .unwrap_err();

            assert!(matches!(err, Error::InvalidCredential(_)));
            assert_eq!(provider.token_calls.load(Ordering::SeqCst), 2);
            assert_eq!(api_client.api_calls.load(Ordering::SeqCst), 2);
        });
    }
}
