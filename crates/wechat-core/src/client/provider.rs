use super::token::{AccessToken, AccessTokenWire};
use crate::client::HttpClient;
use crate::utils::{MpResponse, ResponseExt, build_request};
use crate::{Result, constants};
use async_trait::async_trait;
use http::Method;
use std::sync::Arc;

#[async_trait]
pub trait TokenProvider: Send + Sync {
    async fn fetch_token(&self, force_refresh: bool) -> Result<AccessToken>;
}

#[derive(Clone)]
pub struct StableTokenProvider {
    app_id: String,
    secret: String,
    endpoint: String,
    client: Arc<dyn HttpClient>,
}

impl StableTokenProvider {
    pub fn new(
        app_id: impl Into<String>,
        secret: impl Into<String>,
        client: Arc<dyn HttpClient>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            secret: secret.into(),
            endpoint: constants::STABLE_ACCESS_TOKEN_END_POINT.to_string(),
            client,
        }
    }

    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }
}

#[async_trait]
impl TokenProvider for StableTokenProvider {
    async fn fetch_token(&self, force_refresh: bool) -> Result<AccessToken> {
        let body = serde_json::json!({
            "grant_type": "client_credential",
            "appid": self.app_id,
            "secret": self.secret,
            "force_refresh": force_refresh,
        });
        let request = build_request(&self.endpoint, Method::POST, None, None, Some(body))?;
        let response = self.client.execute(request).await?;
        response.ensure_success()?;
        let wire =
            serde_json::from_slice::<MpResponse<AccessTokenWire>>(response.body())?.extract()?;
        Ok(wire.into_access_token())
    }
}

#[derive(Clone)]
pub struct NonStableTokenProvider {
    app_id: String,
    secret: String,
    endpoint: String,
    client: Arc<dyn HttpClient>,
}

impl NonStableTokenProvider {
    pub fn new(
        app_id: impl Into<String>,
        secret: impl Into<String>,
        client: Arc<dyn HttpClient>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            secret: secret.into(),
            endpoint: constants::ACCESS_TOKEN_END_POINT.to_string(),
            client,
        }
    }

    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }
}

#[async_trait]
impl TokenProvider for NonStableTokenProvider {
    async fn fetch_token(&self, _force_refresh: bool) -> Result<AccessToken> {
        let body = serde_json::json!({
            "grant_type": "client_credential",
            "appid": self.app_id,
            "secret": self.secret,
        });
        let request = build_request(&self.endpoint, Method::POST, None, None, Some(body))?;
        let response = self.client.execute(request).await?;
        response.ensure_success()?;
        let wire =
            serde_json::from_slice::<MpResponse<AccessTokenWire>>(response.body())?.extract()?;
        Ok(wire.into_access_token())
    }
}
