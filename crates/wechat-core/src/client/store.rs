use super::token::TokenSnapshot;
use crate::Result;
use async_trait::async_trait;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[async_trait]
pub trait TokenStore: Send + Sync {
    async fn load(&self) -> Result<Option<TokenSnapshot>>;
    async fn save(&self, snapshot: TokenSnapshot) -> Result<()>;

    async fn save_if_newer(&self, snapshot: TokenSnapshot) -> Result<bool> {
        if let Some(existing) = self.load().await?
            && existing.generation >= snapshot.generation
        {
            return Ok(false);
        }
        self.save(snapshot).await?;
        Ok(true)
    }
}

#[derive(Default)]
pub struct MemoryTokenStore {
    inner: RwLock<Option<TokenSnapshot>>,
}

impl MemoryTokenStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn read_guard(&self) -> RwLockReadGuard<'_, Option<TokenSnapshot>> {
        self.inner.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write_guard(&self) -> RwLockWriteGuard<'_, Option<TokenSnapshot>> {
        self.inner.write().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl TokenStore for MemoryTokenStore {
    async fn load(&self) -> Result<Option<TokenSnapshot>> {
        let guard = self.read_guard();
        Ok(guard.clone())
    }

    async fn save(&self, snapshot: TokenSnapshot) -> Result<()> {
        let mut guard = self.write_guard();
        match &*guard {
            Some(existing) if existing.generation >= snapshot.generation => Ok(()),
            _ => {
                *guard = Some(snapshot);
                Ok(())
            }
        }
    }
}
