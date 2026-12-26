//! 微信小程序小程序链接生成模块
//!
//! ## 功能
//! - [`short_link`] 生成电商短链接
//! - [`scheme`] 生成/查询 URL Scheme 与 NFC Scheme
//! - [`url_link`] 生成/查询加密 URL Link
//!
pub mod common;
pub mod scheme;
pub mod short_link;
pub mod url_link;

use crate::WechatMinapp;
pub use common::{ExpireType, JumpWxa, LinkInfo, QueryType, QuotaInfo};
pub use scheme::{
    GenerateNfcSchemeArgs, GenerateNfcSchemeResponse, GenerateSchemeArgs, GenerateSchemeResponse,
    QuerySchemeArgs, QuerySchemeResponse, SchemeInfo,
};
pub use short_link::{ShortLink, ShortLinkArgs};
pub use url_link::{
    CloudBase, GenerateUrlLinkArgs, GenerateUrlLinkResponse, QueryUrlLinkArgs,
    QueryUrlLinkResponse, UrlLinkInfo,
};

pub struct Link {
    pub client: WechatMinapp,
}

impl Link {
    pub fn new(client: WechatMinapp) -> Self {
        Link { client }
    }
}
