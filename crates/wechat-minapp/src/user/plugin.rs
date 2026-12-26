use super::User;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::{debug, instrument};
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 获取插件用户 openpid 的响应 (getPluginOpenPId)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPluginOpenPIdResponse {
    #[serde(default)]
    pub openpid: String,
}

impl GetPluginOpenPIdResponse {
    pub fn openpid(&self) -> &str {
        &self.openpid
    }
}

impl User {
    /// 获取插件用户 openpid (getPluginOpenPId)
    ///
    /// 通过 `wx.pluginLogin` 获得插件用户标志凭证 code 后，调用此接口换取插件用户唯一标识 openpid。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/user-info/basic-info/api_getpluginopenpid.html)
    #[instrument(skip(self, code))]
    pub async fn get_plugin_open_pid(&self, code: &str) -> Result<GetPluginOpenPIdResponse> {
        if code.trim().is_empty() {
            return Err(Error::InvalidParameter("code 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::json!({
            "code": code,
        });

        let request = RequestBuilder::new(constants::GET_PLUGIN_OPEN_PID_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let response = self.client.core.client.execute(request).await?;
        debug!("get plugin openpid response: {:#?}", response);
        response.to_json()
    }
}
