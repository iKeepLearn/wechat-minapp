//! 微信小程序服务端常用接口的 RUST SDK
//!
//! [actix web + 小程序端 完整示例](https://github.com/ikeeplearn/wechat-minapp/tree/master/examples)
//!
//! # 功能
//!
//! - 访问令牌：普通版与稳定版 `access_token` 的获取、缓存与自动刷新
//! - 小程序登录：登录凭证校验（`code2Session`）、登录态检验与重置
//! - 用户信息：获取手机号、检查加密信息、支付后获取 UnionID、获取插件用户 openpid、获取用户 encryptKey
//! - 小程序码与链接：小程序码、不限制的小程序码、小程序二维码、ShortLink、URL Scheme、NFC Scheme、URL Link
//! - 内容安全：文本内容安全检测、多媒体内容安全识别、用户安全等级评估
//! - 消息相关：发送订阅消息、订阅消息模板管理、动态消息、服务卡片
//!
//! # 模块
//!
//! - [`user`]：登录与用户信息相关接口
//! - [`qr`]：小程序码与小程序二维码相关接口
//! - [`link`]：ShortLink、URL Scheme 与 URL Link 相关接口
//! - [`minapp_security`]：内容安全与用户安全等级相关接口
//! - [`template_message`]：订阅消息、模板管理、动态消息与服务卡片相关接口
//! - [`new_type`]：参数校验 newtype（如页面路径、query、场景值等）
//! - [`constants`]：微信 API 端点常量
//!
//! # 特性
//! - 异步支持
//! - 丰富的接口支持
//! - HTTP 客户端和接口调用凭据存储读取方式分离，可以按自己的需求实现不同的 HTTP 客户端和接口调用凭据存储读取方式。
//! - 支持稳定版和普通版访问令牌
//! - 良好的错误处理
//! - 参数校验 newtype 与 Builder 模式
//! - 简单易用的 API
//! - 详细的文档
//! - 单元测试覆盖

// 重新导出 core 的内容
pub use wechat_core::{
    AccessToken, AppConfig, AuthedRequestSpec, Clock, HttpClient, MemoryTokenStore,
    NonStableTokenProvider, StableTokenProvider, SystemClock, TokenKind, TokenManager, TokenPolicy,
    TokenProvider, TokenSnapshot, TokenStore, WechatCore, WechatCoreBuilder, WechatCoreConfig,
    append_access_token_query,
    client::ReqwestHttpClient,
    error::{Error, ErrorCode, Result},
    utils::{MultipartField, RequestBuilder, ResponseExt, build_request, parse_query, parse_url},
};

pub mod constants;
pub mod link;
pub mod minapp_security;
pub mod new_type;
pub mod qr;
pub mod template_message;
pub mod user;

use serde::de::DeserializeOwned;
use std::{fmt, sync::Arc, time::Duration};

/// 微信小程序 SDK 客户端，向后兼容
#[derive(Debug, Clone)]
pub struct WechatMinapp {
    pub core: WechatCore,
}

/// 微信服务号 Builder，包装 `WechatCoreBuilder` 以保持与 `WechatCore` 一致的扩展性
pub struct WechatMinappBuilder {
    inner: WechatCoreBuilder,
}

impl fmt::Debug for WechatMinappBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WechatMinappBuilder")
            .field("inner", &self.inner)
            .finish()
    }
}

impl WechatMinappBuilder {
    pub fn new(app_id: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            inner: WechatCoreBuilder::new(app_id, secret),
        }
    }

    pub fn token_kind(mut self, token_kind: TokenKind) -> Self {
        self.inner = self.inner.token_kind(token_kind);
        self
    }

    pub fn timeout(mut self, timeout: Option<Duration>) -> Self {
        self.inner = self.inner.timeout(timeout);
        self
    }

    pub fn token_policy(mut self, policy: TokenPolicy) -> Self {
        self.inner = self.inner.token_policy(policy);
        self
    }

    pub fn http_client(mut self, client: Arc<dyn HttpClient>) -> Self {
        self.inner = self.inner.http_client(client);
        self
    }

    pub fn token_provider(mut self, provider: Arc<dyn TokenProvider>) -> Self {
        self.inner = self.inner.token_provider(provider);
        self
    }

    pub fn token_store(mut self, store: Arc<dyn TokenStore>) -> Self {
        self.inner = self.inner.token_store(store);
        self
    }

    pub fn clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.inner = self.inner.clock(clock);
        self
    }

    pub fn build(self) -> Result<WechatMinapp> {
        Ok(WechatMinapp {
            core: self.inner.build()?,
        })
    }
}

impl WechatMinapp {
    /// 使用默认配置创建客户端
    pub fn new(app_id: &str, secret: &str) -> Self {
        Self {
            core: WechatCore::new(app_id, secret),
        }
    }

    /// 使用链式 Builder 配置客户端
    pub fn builder(app_id: impl Into<String>, secret: impl Into<String>) -> WechatMinappBuilder {
        WechatMinappBuilder::new(app_id, secret)
    }

    /// 使用自定义 HTTP 客户端、TokenProvider、TokenStore 和 TokenPolicy 创建客户端
    pub fn custom(
        app_id: impl Into<String>,
        secret: impl Into<String>,
        http_client: Arc<dyn HttpClient>,
        provider: Arc<dyn TokenProvider>,
        store: Arc<dyn TokenStore>,
        policy: TokenPolicy,
    ) -> Self {
        Self {
            core: WechatCore::custom(app_id, secret, http_client, provider, store, policy),
        }
    }

    /// 获取 access token 字符串
    pub async fn token(&self) -> Result<String> {
        self.core.token().await
    }

    /// 获取包含过期时间与 generation 的 token 快照
    pub async fn token_snapshot(&self) -> Result<TokenSnapshot> {
        self.core.token_snapshot().await
    }

    /// 主动刷新 access token
    pub async fn refresh_token(&self) -> Result<TokenSnapshot> {
        self.core.refresh_token().await
    }

    /// 获取 app config（Debug 输出已脱敏 secret）
    pub fn app_config(&self) -> AppConfig {
        self.core.app_config()
    }

    /// 获取内部 core client 引用
    pub fn client(&self) -> &WechatCore {
        &self.core
    }

    /// 执行带自动 `access_token` 注入与 `40001` 刷新重试的原始 HTTP 请求
    pub async fn execute_authed<F>(&self, build_with_token: F) -> Result<http::Response<Vec<u8>>>
    where
        F: FnMut(&str) -> Result<http::Request<Vec<u8>>>,
    {
        self.core.execute_authed(build_with_token).await
    }

    /// 执行带自动 `access_token` 注入与 `40001` 刷新重试的 JSON 请求（闭包构造请求）
    pub async fn request_json<F, T>(&self, build_with_token: F) -> Result<T>
    where
        F: FnMut(&str) -> Result<http::Request<Vec<u8>>>,
        T: DeserializeOwned + fmt::Debug,
    {
        self.core.request_json(build_with_token).await
    }

    /// 基于 `AuthedRequestSpec` 执行带自动 `access_token` 注入与 `40001` 刷新重试的 JSON 请求
    pub async fn request_authed_json<T>(&self, spec: &AuthedRequestSpec) -> Result<T>
    where
        T: DeserializeOwned + fmt::Debug,
    {
        self.core.request_authed_json(spec).await
    }
}

impl From<WechatCore> for WechatMinapp {
    fn from(core: WechatCore) -> Self {
        Self { core }
    }
}

impl AsRef<WechatCore> for WechatMinapp {
    fn as_ref(&self) -> &WechatCore {
        &self.core
    }
}

// 向后兼容别名
pub type WechatMinappSDK = WechatMinapp;
pub type NormalToken = NonStableTokenProvider;

// 错误转换实现
impl From<crate::new_type::PagePathError> for Error {
    fn from(value: crate::new_type::PagePathError) -> Self {
        Error::InvalidParameter(value.to_string())
    }
}

impl From<crate::new_type::ValidationSceneError> for Error {
    fn from(value: crate::new_type::ValidationSceneError) -> Self {
        Error::InvalidParameter(value.to_string())
    }
}

impl From<crate::new_type::LinkQueryError> for Error {
    fn from(value: crate::new_type::LinkQueryError) -> Self {
        Error::InvalidParameter(value.to_string())
    }
}
