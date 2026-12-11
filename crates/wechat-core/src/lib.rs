//! 运行时中立的微信 SDK 核心基础库 (`wechat-core`)。

pub mod client;
pub mod constants;
pub mod error;
pub mod utils;

#[cfg(feature = "reqwest-client")]
pub use client::ReqwestHttpClient;
pub use client::{
    AccessToken, AppConfig, AuthedRequestSpec, Clock, HttpClient, MemoryTokenStore,
    NonStableTokenProvider, StableTokenProvider, SystemClock, TokenKind, TokenManager, TokenPolicy,
    TokenProvider, TokenSnapshot, TokenStore, WechatCore, WechatCoreBuilder, WechatCoreConfig,
    append_access_token_query,
};
pub use error::{Error, ErrorCode, Result};
