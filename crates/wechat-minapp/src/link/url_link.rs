use super::Link;
use super::common::{
    ExpireType, LinkInfo, QueryType, QuotaInfo, validate_expire, validate_optional_string,
};
use crate::constants;
use crate::new_type::{LinkPath, LinkQuery};
use crate::qr::MinappEnvVersion;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// URL Link 信息
pub type UrlLinkInfo = LinkInfo;

/// 云开发静态网站自定义 H5 配置参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudBase {
    env: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resource_appid: Option<String>,
}

/// 云开发静态网站自定义 H5 配置参数构建器
#[derive(Debug, Default)]
pub struct CloudBaseBuilder {
    env: Option<String>,
    domain: Option<String>,
    path: Option<String>,
    query: Option<String>,
    resource_appid: Option<String>,
}

impl CloudBase {
    pub fn builder() -> CloudBaseBuilder {
        CloudBaseBuilder::new()
    }

    pub fn env(&self) -> &str {
        &self.env
    }

    pub fn domain(&self) -> Option<&str> {
        self.domain.as_deref()
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    pub fn resource_appid(&self) -> Option<&str> {
        self.resource_appid.as_deref()
    }
}

impl CloudBaseBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 云开发环境（必填）
    pub fn env(mut self, env: impl Into<String>) -> Self {
        self.env = Some(env.into());
        self
    }

    /// 静态网站自定义域名，不填则使用默认域名
    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    /// 云开发静态网站 H5 页面路径，不可携带 query
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 云开发静态网站 H5 页面 query 参数
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// 第三方批量代云开发时必填，表示创建该 env 的 appid
    pub fn resource_appid(mut self, resource_appid: impl Into<String>) -> Self {
        self.resource_appid = Some(resource_appid.into());
        self
    }

    pub fn build(self) -> Result<CloudBase> {
        let env = self
            .env
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("cloud_base.env 不能为空".to_string()))?;
        let domain = validate_optional_string(self.domain, "cloud_base.domain")?;
        let path = match self.path {
            Some(path) => Some(LinkPath::new(path)?.into_inner()),
            None => None,
        };
        let query = match self.query {
            Some(query) => Some(LinkQuery::new(query)?.into_inner()),
            None => None,
        };
        let resource_appid =
            validate_optional_string(self.resource_appid, "cloud_base.resource_appid")?;

        Ok(CloudBase {
            env,
            domain,
            path,
            query,
            resource_appid,
        })
    }
}

/// 获取加密 URLLink 的参数 (generateUrlLink)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateUrlLinkArgs {
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_expire: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_type: Option<ExpireType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_interval: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cloud_base: Option<CloudBase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    env_version: Option<MinappEnvVersion>,
}

/// 获取加密 URLLink 参数构建器
#[derive(Debug, Default)]
pub struct GenerateUrlLinkArgsBuilder {
    path: Option<String>,
    query: Option<String>,
    is_expire: Option<bool>,
    expire_type: Option<ExpireType>,
    expire_time: Option<u64>,
    expire_interval: Option<u32>,
    cloud_base: Option<CloudBase>,
    env_version: Option<MinappEnvVersion>,
}

impl GenerateUrlLinkArgs {
    pub fn builder() -> GenerateUrlLinkArgsBuilder {
        GenerateUrlLinkArgsBuilder::new()
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    pub fn is_expire(&self) -> Option<bool> {
        self.is_expire
    }

    pub fn expire_type(&self) -> Option<ExpireType> {
        self.expire_type
    }

    pub fn expire_time(&self) -> Option<u64> {
        self.expire_time
    }

    pub fn expire_interval(&self) -> Option<u32> {
        self.expire_interval
    }

    pub fn cloud_base(&self) -> Option<&CloudBase> {
        self.cloud_base.as_ref()
    }

    pub fn env_version(&self) -> Option<&MinappEnvVersion> {
        self.env_version.as_ref()
    }
}

impl GenerateUrlLinkArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn with_is_expire(mut self) -> Self {
        self.is_expire = Some(true);
        self
    }

    pub fn is_expire(mut self, is_expire: bool) -> Self {
        self.is_expire = Some(is_expire);
        self
    }

    pub fn expire_type(mut self, expire_type: ExpireType) -> Self {
        self.expire_type = Some(expire_type);
        self
    }

    pub fn expire_time(mut self, expire_time: u64) -> Self {
        self.expire_time = Some(expire_time);
        self
    }

    pub fn expire_interval(mut self, expire_interval: u32) -> Self {
        self.expire_interval = Some(expire_interval);
        self
    }

    pub fn cloud_base(mut self, cloud_base: CloudBase) -> Self {
        self.cloud_base = Some(cloud_base);
        self
    }

    pub fn env_version(mut self, env_version: MinappEnvVersion) -> Self {
        self.env_version = Some(env_version);
        self
    }

    pub fn build(self) -> Result<GenerateUrlLinkArgs> {
        let path = match self.path {
            Some(path) => Some(LinkPath::new(path)?.into_inner()),
            None => None,
        };
        let query = match self.query {
            Some(query) => Some(LinkQuery::new(query)?.into_inner()),
            None => None,
        };
        let (is_expire, expire_type) = validate_expire(
            self.is_expire,
            self.expire_type,
            self.expire_time,
            self.expire_interval,
        )?;

        Ok(GenerateUrlLinkArgs {
            path,
            query,
            is_expire,
            expire_type,
            expire_time: self.expire_time,
            expire_interval: self.expire_interval,
            cloud_base: self.cloud_base,
            env_version: self.env_version,
        })
    }
}

/// 获取加密 URLLink 的响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateUrlLinkResponse {
    #[serde(default)]
    pub url_link: String,
}

impl GenerateUrlLinkResponse {
    pub fn url_link(&self) -> &str {
        &self.url_link
    }
}

/// 查询加密 URLLink 的参数 (queryUrlLink)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryUrlLinkArgs {
    #[serde(skip_serializing_if = "Option::is_none")]
    url_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query_type: Option<QueryType>,
}

/// 查询加密 URLLink 参数构建器
#[derive(Debug, Default)]
pub struct QueryUrlLinkArgsBuilder {
    url_link: Option<String>,
    query_type: Option<QueryType>,
}

impl QueryUrlLinkArgs {
    pub fn builder() -> QueryUrlLinkArgsBuilder {
        QueryUrlLinkArgsBuilder::new()
    }

    pub fn url_link(&self) -> Option<&str> {
        self.url_link.as_deref()
    }

    pub fn query_type(&self) -> Option<QueryType> {
        self.query_type
    }
}

impl QueryUrlLinkArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn url_link(mut self, url_link: impl Into<String>) -> Self {
        self.url_link = Some(url_link.into());
        self
    }

    pub fn query_type(mut self, query_type: QueryType) -> Self {
        self.query_type = Some(query_type);
        self
    }

    pub fn build(self) -> Result<QueryUrlLinkArgs> {
        let url_link = validate_optional_string(self.url_link, "url_link")?;
        Ok(QueryUrlLinkArgs {
            url_link,
            query_type: self.query_type,
        })
    }
}

/// 查询加密 URLLink 的响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryUrlLinkResponse {
    #[serde(default)]
    pub url_link_info: Option<UrlLinkInfo>,
    #[serde(default)]
    pub quota_info: Option<QuotaInfo>,
}

impl Link {
    /// 获取加密 URLLink (generateUrlLink)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/qrcode-link/url-link/api_generateurllink.html)
    pub async fn generate_url_link(
        &self,
        args: GenerateUrlLinkArgs,
    ) -> Result<GenerateUrlLinkResponse> {
        debug!("generate url link args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::GENERATE_URL_LINK_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("generate url link response: {:#?}", response);
        response.to_json()
    }

    /// 查询加密 URLLink (queryUrlLink)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/qrcode-link/url-link/api_queryurllink.html)
    pub async fn query_url_link(&self, args: QueryUrlLinkArgs) -> Result<QueryUrlLinkResponse> {
        debug!("query url link args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::QUERY_URL_LINK_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("query url link response: {:#?}", response);
        response.to_json()
    }
}
