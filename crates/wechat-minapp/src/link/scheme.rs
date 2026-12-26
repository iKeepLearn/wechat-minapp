use super::Link;
use super::common::{
    ExpireType, JumpWxa, LinkInfo, QueryType, QuotaInfo, build_jump_wxa, validate_expire,
    validate_optional_string,
};
use crate::constants;
use crate::qr::MinappEnvVersion;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// scheme 信息
pub type SchemeInfo = LinkInfo;

/// 获取加密 scheme 码的参数 (generateScheme)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateSchemeArgs {
    #[serde(skip_serializing_if = "Option::is_none")]
    jump_wxa: Option<JumpWxa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_expire: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_type: Option<ExpireType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_interval: Option<u32>,
}

/// 获取加密 scheme 码参数构建器
#[derive(Debug, Default)]
pub struct GenerateSchemeArgsBuilder {
    jump_wxa: Option<JumpWxa>,
    path: Option<String>,
    query: Option<String>,
    env_version: Option<MinappEnvVersion>,
    is_expire: Option<bool>,
    expire_type: Option<ExpireType>,
    expire_time: Option<u64>,
    expire_interval: Option<u32>,
}

impl GenerateSchemeArgs {
    pub fn builder() -> GenerateSchemeArgsBuilder {
        GenerateSchemeArgsBuilder::new()
    }

    pub fn jump_wxa(&self) -> Option<&JumpWxa> {
        self.jump_wxa.as_ref()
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
}

impl GenerateSchemeArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置 `jump_wxa` 对象
    pub fn jump_wxa(mut self, jump_wxa: JumpWxa) -> Self {
        self.jump_wxa = Some(jump_wxa);
        self
    }

    /// 设置跳转的小程序页面路径（不可携带 query）
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 设置跳转的小程序 query
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// 设置要打开的小程序版本
    pub fn env_version(mut self, env_version: MinappEnvVersion) -> Self {
        self.env_version = Some(env_version);
        self
    }

    /// 设置生成的 scheme 码为到期失效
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

    /// 到期失效的 Unix 时间戳（`expire_type` 为 0 时必填）
    pub fn expire_time(mut self, expire_time: u64) -> Self {
        self.expire_time = Some(expire_time);
        self
    }

    /// 到期失效间隔天数（`expire_type` 为 1 时必填，范围 1-30）
    pub fn expire_interval(mut self, expire_interval: u32) -> Self {
        self.expire_interval = Some(expire_interval);
        self
    }

    pub fn build(self) -> Result<GenerateSchemeArgs> {
        let has_direct_jump =
            self.path.is_some() || self.query.is_some() || self.env_version.is_some();
        let jump_wxa = if let Some(jump_wxa) = self.jump_wxa {
            if has_direct_jump {
                return Err(Error::InvalidParameter(
                    "jump_wxa 与 path/query/env_version 不能同时设置".to_string(),
                ));
            }
            Some(jump_wxa)
        } else {
            build_jump_wxa(self.path, self.query, self.env_version)?
        };

        let (is_expire, expire_type) = validate_expire(
            self.is_expire,
            self.expire_type,
            self.expire_time,
            self.expire_interval,
        )?;

        Ok(GenerateSchemeArgs {
            jump_wxa,
            is_expire,
            expire_type,
            expire_time: self.expire_time,
            expire_interval: self.expire_interval,
        })
    }
}

/// 获取加密 scheme 码的响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateSchemeResponse {
    #[serde(default)]
    pub openlink: String,
}

impl GenerateSchemeResponse {
    pub fn openlink(&self) -> &str {
        &self.openlink
    }
}

/// 查询 scheme 码的参数 (queryScheme)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuerySchemeArgs {
    #[serde(skip_serializing_if = "Option::is_none")]
    scheme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query_type: Option<QueryType>,
}

/// 查询 scheme 码参数构建器
#[derive(Debug, Default)]
pub struct QuerySchemeArgsBuilder {
    scheme: Option<String>,
    query_type: Option<QueryType>,
}

impl QuerySchemeArgs {
    pub fn builder() -> QuerySchemeArgsBuilder {
        QuerySchemeArgsBuilder::new()
    }

    pub fn scheme(&self) -> Option<&str> {
        self.scheme.as_deref()
    }

    pub fn query_type(&self) -> Option<QueryType> {
        self.query_type
    }
}

impl QuerySchemeArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scheme(mut self, scheme: impl Into<String>) -> Self {
        self.scheme = Some(scheme.into());
        self
    }

    pub fn query_type(mut self, query_type: QueryType) -> Self {
        self.query_type = Some(query_type);
        self
    }

    pub fn build(self) -> Result<QuerySchemeArgs> {
        let scheme = validate_optional_string(self.scheme, "scheme")?;
        Ok(QuerySchemeArgs {
            scheme,
            query_type: self.query_type,
        })
    }
}

/// 查询 scheme 码的响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuerySchemeResponse {
    #[serde(default)]
    pub scheme_info: Option<SchemeInfo>,
    #[serde(default)]
    pub quota_info: Option<QuotaInfo>,
}

/// 获取 NFC 的小程序 scheme 的参数 (generateNFCScheme)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateNfcSchemeArgs {
    #[serde(skip_serializing_if = "Option::is_none")]
    jump_wxa: Option<JumpWxa>,
    model_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    sn: Option<String>,
}

/// 获取 NFC 的小程序 scheme 参数构建器
#[derive(Debug, Default)]
pub struct GenerateNfcSchemeArgsBuilder {
    jump_wxa: Option<JumpWxa>,
    path: Option<String>,
    query: Option<String>,
    env_version: Option<MinappEnvVersion>,
    model_id: Option<String>,
    sn: Option<String>,
}

impl GenerateNfcSchemeArgs {
    pub fn builder() -> GenerateNfcSchemeArgsBuilder {
        GenerateNfcSchemeArgsBuilder::new()
    }

    pub fn jump_wxa(&self) -> Option<&JumpWxa> {
        self.jump_wxa.as_ref()
    }

    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    pub fn sn(&self) -> Option<&str> {
        self.sn.as_deref()
    }
}

impl GenerateNfcSchemeArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn jump_wxa(mut self, jump_wxa: JumpWxa) -> Self {
        self.jump_wxa = Some(jump_wxa);
        self
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn env_version(mut self, env_version: MinappEnvVersion) -> Self {
        self.env_version = Some(env_version);
        self
    }

    /// scheme 对应的设备 model_id（必填）
    pub fn model_id(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }

    /// scheme 对应的设备 sn，仅一机一码时填写
    pub fn sn(mut self, sn: impl Into<String>) -> Self {
        self.sn = Some(sn.into());
        self
    }

    pub fn build(self) -> Result<GenerateNfcSchemeArgs> {
        let model_id = self
            .model_id
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("model_id 不能为空".to_string()))?;
        let sn = validate_optional_string(self.sn, "sn")?;

        let has_direct_jump =
            self.path.is_some() || self.query.is_some() || self.env_version.is_some();
        let jump_wxa = if let Some(jump_wxa) = self.jump_wxa {
            if has_direct_jump {
                return Err(Error::InvalidParameter(
                    "jump_wxa 与 path/query/env_version 不能同时设置".to_string(),
                ));
            }
            Some(jump_wxa)
        } else {
            build_jump_wxa(self.path, self.query, self.env_version)?
        };

        Ok(GenerateNfcSchemeArgs {
            jump_wxa,
            model_id,
            sn,
        })
    }
}

/// 获取 NFC 的小程序 scheme 的响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateNfcSchemeResponse {
    #[serde(default)]
    pub openlink: String,
}

impl GenerateNfcSchemeResponse {
    pub fn openlink(&self) -> &str {
        &self.openlink
    }
}

impl Link {
    /// 获取加密 scheme 码 (generateScheme)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/qrcode-link/url-scheme/api_generatescheme.html)
    pub async fn generate_scheme(
        &self,
        args: GenerateSchemeArgs,
    ) -> Result<GenerateSchemeResponse> {
        debug!("generate scheme args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::GENERATE_SCHEME_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("generate scheme response: {:#?}", response);
        response.to_json()
    }

    /// 查询 scheme 码 (queryScheme)
    ///
    /// 支持查询加密 scheme 和明文 scheme。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/qrcode-link/url-scheme/api_queryscheme.html)
    pub async fn query_scheme(&self, args: QuerySchemeArgs) -> Result<QuerySchemeResponse> {
        debug!("query scheme args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::QUERY_SCHEME_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("query scheme response: {:#?}", response);
        response.to_json()
    }

    /// 获取 NFC 的小程序 scheme (generateNFCScheme)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/qrcode-link/url-scheme/api_generatenfcscheme.html)
    pub async fn generate_nfc_scheme(
        &self,
        args: GenerateNfcSchemeArgs,
    ) -> Result<GenerateNfcSchemeResponse> {
        debug!("generate nfc scheme args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::GENERATE_NFC_SCHEME_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("generate nfc scheme response: {:#?}", response);
        response.to_json()
    }
}
