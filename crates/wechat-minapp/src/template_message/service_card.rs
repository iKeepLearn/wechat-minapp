use super::{MessageResponse, TemplateMessage};
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 激活与更新服务卡片的参数 (setUserNotify)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetUserNotifyArgs {
    openid: String,
    notify_type: i64,
    notify_code: String,
    content_json: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    check_json: Option<String>,
}

/// 激活与更新服务卡片参数构建器
#[derive(Debug, Default)]
pub struct SetUserNotifyArgsBuilder {
    openid: Option<String>,
    notify_type: Option<i64>,
    notify_code: Option<String>,
    content_json: Option<String>,
    check_json: Option<String>,
}

impl SetUserNotifyArgs {
    pub fn builder() -> SetUserNotifyArgsBuilder {
        SetUserNotifyArgsBuilder::new()
    }

    pub fn openid(&self) -> &str {
        &self.openid
    }

    pub fn notify_type(&self) -> i64 {
        self.notify_type
    }

    pub fn notify_code(&self) -> &str {
        &self.notify_code
    }

    pub fn content_json(&self) -> &str {
        &self.content_json
    }

    pub fn check_json(&self) -> Option<&str> {
        self.check_json.as_deref()
    }
}

impl SetUserNotifyArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    pub fn notify_type(mut self, notify_type: i64) -> Self {
        self.notify_type = Some(notify_type);
        self
    }

    pub fn notify_code(mut self, notify_code: impl Into<String>) -> Self {
        self.notify_code = Some(notify_code.into());
        self
    }

    pub fn content_json(mut self, content_json: impl Into<String>) -> Self {
        self.content_json = Some(content_json.into());
        self
    }

    /// 微信支付订单号验证字段，当将微信支付订单号作为 notify_code 时，在激活时需要传入
    pub fn check_json(mut self, check_json: impl Into<String>) -> Self {
        self.check_json = Some(check_json.into());
        self
    }

    pub fn build(self) -> Result<SetUserNotifyArgs> {
        let openid = required_string(self.openid, "openid")?;
        let notify_type = required_notify_type(self.notify_type)?;
        let notify_code = required_string(self.notify_code, "notify_code")?;
        let content_json = required_string(self.content_json, "content_json")?;
        let check_json = optional_non_empty_string(self.check_json, "check_json")?;

        Ok(SetUserNotifyArgs {
            openid,
            notify_type,
            notify_code,
            content_json,
            check_json,
        })
    }
}

/// 更新服务卡片扩展信息的参数 (setUserNotifyExt)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetUserNotifyExtArgs {
    openid: String,
    notify_type: i64,
    notify_code: String,
    ext_json: String,
}

/// 更新服务卡片扩展信息参数构建器
#[derive(Debug, Default)]
pub struct SetUserNotifyExtArgsBuilder {
    openid: Option<String>,
    notify_type: Option<i64>,
    notify_code: Option<String>,
    ext_json: Option<String>,
}

impl SetUserNotifyExtArgs {
    pub fn builder() -> SetUserNotifyExtArgsBuilder {
        SetUserNotifyExtArgsBuilder::new()
    }

    pub fn openid(&self) -> &str {
        &self.openid
    }

    pub fn notify_type(&self) -> i64 {
        self.notify_type
    }

    pub fn notify_code(&self) -> &str {
        &self.notify_code
    }

    pub fn ext_json(&self) -> &str {
        &self.ext_json
    }
}

impl SetUserNotifyExtArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    pub fn notify_type(mut self, notify_type: i64) -> Self {
        self.notify_type = Some(notify_type);
        self
    }

    pub fn notify_code(mut self, notify_code: impl Into<String>) -> Self {
        self.notify_code = Some(notify_code.into());
        self
    }

    pub fn ext_json(mut self, ext_json: impl Into<String>) -> Self {
        self.ext_json = Some(ext_json.into());
        self
    }

    pub fn build(self) -> Result<SetUserNotifyExtArgs> {
        let openid = required_string(self.openid, "openid")?;
        let notify_type = required_notify_type(self.notify_type)?;
        let notify_code = required_string(self.notify_code, "notify_code")?;
        let ext_json = required_string(self.ext_json, "ext_json")?;

        Ok(SetUserNotifyExtArgs {
            openid,
            notify_type,
            notify_code,
            ext_json,
        })
    }
}

/// 查询服务卡片状态的参数 (getUserNotify)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserNotifyArgs {
    openid: String,
    notify_code: String,
    notify_type: i64,
}

/// 查询服务卡片状态参数构建器
#[derive(Debug, Default)]
pub struct GetUserNotifyArgsBuilder {
    openid: Option<String>,
    notify_code: Option<String>,
    notify_type: Option<i64>,
}

impl GetUserNotifyArgs {
    pub fn builder() -> GetUserNotifyArgsBuilder {
        GetUserNotifyArgsBuilder::new()
    }

    pub fn openid(&self) -> &str {
        &self.openid
    }

    pub fn notify_code(&self) -> &str {
        &self.notify_code
    }

    pub fn notify_type(&self) -> i64 {
        self.notify_type
    }
}

impl GetUserNotifyArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    pub fn notify_code(mut self, notify_code: impl Into<String>) -> Self {
        self.notify_code = Some(notify_code.into());
        self
    }

    pub fn notify_type(mut self, notify_type: i64) -> Self {
        self.notify_type = Some(notify_type);
        self
    }

    pub fn build(self) -> Result<GetUserNotifyArgs> {
        let openid = required_string(self.openid, "openid")?;
        let notify_code = required_string(self.notify_code, "notify_code")?;
        let notify_type = required_notify_type(self.notify_type)?;
        Ok(GetUserNotifyArgs {
            openid,
            notify_code,
            notify_type,
        })
    }
}

/// 服务卡片状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserNotifyInfo {
    #[serde(default)]
    pub notify_type: i64,
    #[serde(default)]
    pub content_json: String,
    #[serde(default)]
    pub code_state: u32,
    #[serde(default)]
    pub code_expire_time: u64,
}

/// 查询服务卡片状态响应 (getUserNotify)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserNotifyResponse {
    #[serde(default)]
    pub notify_info: Option<UserNotifyInfo>,
}

fn required_string(value: Option<String>, field: &str) -> Result<String> {
    value
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| Error::InvalidParameter(format!("{field} 不能为空")))
}

fn optional_non_empty_string(value: Option<String>, field: &str) -> Result<Option<String>> {
    match value {
        Some(v) if v.trim().is_empty() => {
            Err(Error::InvalidParameter(format!("{field} 不能为空字符串")))
        }
        other => Ok(other),
    }
}

fn required_notify_type(value: Option<i64>) -> Result<i64> {
    match value {
        Some(v) if v > 0 => Ok(v),
        Some(_) => Err(Error::InvalidParameter(
            "notify_type 必须大于 0".to_string(),
        )),
        None => Err(Error::InvalidParameter("notify_type 不能为空".to_string())),
    }
}

impl TemplateMessage {
    /// 激活与更新服务卡片 (setUserNotify)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_setusernotify.html)
    pub async fn set_user_notify(&self, args: SetUserNotifyArgs) -> Result<MessageResponse> {
        debug!("set user notify args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::SET_USER_NOTIFY_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("set user notify response: {:#?}", response);
        response.to_json()
    }

    /// 更新服务卡片扩展信息 (setUserNotifyExt)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_setusernotifyext.html)
    pub async fn set_user_notify_ext(&self, args: SetUserNotifyExtArgs) -> Result<MessageResponse> {
        debug!("set user notify ext args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::SET_USER_NOTIFY_EXT_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("set user notify ext response: {:#?}", response);
        response.to_json()
    }

    /// 查询服务卡片状态 (getUserNotify)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_getusernotify.html)
    pub async fn get_user_notify(&self, args: GetUserNotifyArgs) -> Result<GetUserNotifyResponse> {
        debug!("get user notify args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::GET_USER_NOTIFY_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("get user notify response: {:#?}", response);
        response.to_json()
    }
}
