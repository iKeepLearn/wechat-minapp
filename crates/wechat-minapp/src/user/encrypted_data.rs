use super::User;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::{debug, instrument};
use wechat_core::Result;
use wechat_core::utils::{RequestBuilder, ResponseExt, hmac_sha256};

/// 检查加密信息响应 (checkEncryptedData)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckEncryptedDataResponse {
    /// 是否是合法的数据（官方字段名为 `vaild`）
    #[serde(rename = "vaild", alias = "valid", default)]
    pub valid: bool,
    /// 加密数据生成的时间戳
    #[serde(default)]
    pub create_time: Option<u64>,
}

impl CheckEncryptedDataResponse {
    pub fn valid(&self) -> bool {
        self.valid
    }

    pub fn create_time(&self) -> Option<u64> {
        self.create_time
    }
}

/// 用户 encryptKey 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptKeyInfo {
    /// 加密 key
    #[serde(default)]
    pub encrypt_key: String,
    /// key 的版本号
    #[serde(default)]
    pub version: u32,
    /// 剩余有效时间
    #[serde(default)]
    pub expire_in: u64,
    /// 加密 iv
    #[serde(default)]
    pub iv: String,
    /// 创建 key 的时间戳
    #[serde(default)]
    pub create_time: u64,
}

/// 获取用户 encryptKey 的响应 (getUserEncryptKey)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserEncryptKeyResponse {
    /// 用户最近三次的加密 key 列表
    #[serde(default)]
    pub key_info_list: Vec<EncryptKeyInfo>,
}

impl User {
    /// 检查加密信息是否由微信生成 (checkEncryptedData)
    ///
    /// 当前只支持手机号加密数据，只能检测最近 3 天生成的加密数据。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/user-info/basic-info/api_checkencrypteddata.html)
    #[instrument(skip(self, encrypted_msg_hash))]
    pub async fn check_encrypted_data(
        &self,
        encrypted_msg_hash: &str,
    ) -> Result<CheckEncryptedDataResponse> {
        if encrypted_msg_hash.trim().is_empty() {
            return Err(wechat_core::Error::InvalidParameter(
                "encrypted_msg_hash 不能为空".to_string(),
            ));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::json!({
            "encrypted_msg_hash": encrypted_msg_hash,
        });

        let request = RequestBuilder::new(constants::CHECK_ENCRYPTED_DATA_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let response = self.client.core.client.execute(request).await?;
        debug!("check encrypted data response: {:#?}", response);
        response.to_json()
    }

    /// 获取用户 encryptKey (getUserEncryptKey)
    ///
    /// 会获取用户最近 3 次的 key，每个 key 的存活时间为 3600s。
    ///
    /// # 参数
    ///
    /// - `session_key`: 通过 code2Session 接口获得的会话密钥，用于计算登录态签名
    /// - `open_id`: 用户的 openid
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/user-info/internet/api_getuserencryptkey.html)
    #[instrument(skip(self, session_key, open_id))]
    pub async fn get_user_encrypt_key(
        &self,
        session_key: &str,
        open_id: &str,
    ) -> Result<GetUserEncryptKeyResponse> {
        if session_key.is_empty() {
            return Err(wechat_core::Error::InvalidParameter(
                "session_key 不能为空".to_string(),
            ));
        }
        if open_id.trim().is_empty() {
            return Err(wechat_core::Error::InvalidParameter(
                "open_id 不能为空".to_string(),
            ));
        }

        let signature = hmac_sha256(b"", session_key)?;
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "openid": open_id,
            "signature": signature,
            "sig_method": "hmac_sha256",
        });

        let request = RequestBuilder::new(constants::GET_USER_ENCRYPT_KEY_END_POINT)
            .query(query)
            .build()?;

        let response = self.client.core.client.execute(request).await?;
        debug!("get user encrypt key response: {:#?}", response);
        response.to_json()
    }
}
