use super::User;
use crate::constants;
use http::Method;
use serde::{Deserialize, Serialize};
use tracing::{debug, instrument};
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 支付后获取 Unionid 的参数
///
/// `transaction_id` 与 `mch_id` + `out_trade_no` 二选一。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPaidUnionidArgs {
    openid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    transaction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mch_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    out_trade_no: Option<String>,
}

/// 支付后获取 Unionid 参数构建器
#[derive(Debug, Default)]
pub struct GetPaidUnionidArgsBuilder {
    openid: Option<String>,
    transaction_id: Option<String>,
    mch_id: Option<String>,
    out_trade_no: Option<String>,
}

impl GetPaidUnionidArgs {
    pub fn builder() -> GetPaidUnionidArgsBuilder {
        GetPaidUnionidArgsBuilder::new()
    }

    pub fn openid(&self) -> &str {
        &self.openid
    }

    pub fn transaction_id(&self) -> Option<&str> {
        self.transaction_id.as_deref()
    }

    pub fn mch_id(&self) -> Option<&str> {
        self.mch_id.as_deref()
    }

    pub fn out_trade_no(&self) -> Option<&str> {
        self.out_trade_no.as_deref()
    }
}

impl GetPaidUnionidArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 支付用户唯一标识（必填）
    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    /// 微信支付订单号
    pub fn transaction_id(mut self, transaction_id: impl Into<String>) -> Self {
        self.transaction_id = Some(transaction_id.into());
        self
    }

    /// 微信支付分配的商户号（需与 `out_trade_no` 配合使用）
    pub fn mch_id(mut self, mch_id: impl Into<String>) -> Self {
        self.mch_id = Some(mch_id.into());
        self
    }

    /// 微信支付商户订单号（需与 `mch_id` 配合使用）
    pub fn out_trade_no(mut self, out_trade_no: impl Into<String>) -> Self {
        self.out_trade_no = Some(out_trade_no.into());
        self
    }

    pub fn build(self) -> Result<GetPaidUnionidArgs> {
        let openid = self
            .openid
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("openid 不能为空".to_string()))?;

        let transaction_id = non_empty_optional(self.transaction_id, "transaction_id")?;
        let mch_id = non_empty_optional(self.mch_id, "mch_id")?;
        let out_trade_no = non_empty_optional(self.out_trade_no, "out_trade_no")?;

        match (&transaction_id, &mch_id, &out_trade_no) {
            (Some(_), None, None) | (None, Some(_), Some(_)) => {}
            (Some(_), _, _) | (_, Some(_), _) | (_, _, Some(_)) => {
                return Err(Error::InvalidParameter(
                    "transaction_id 与 mch_id + out_trade_no 只能二选一".to_string(),
                ));
            }
            (None, None, None) => {
                return Err(Error::InvalidParameter(
                    "必须提供 transaction_id，或者同时提供 mch_id 和 out_trade_no".to_string(),
                ));
            }
        }

        Ok(GetPaidUnionidArgs {
            openid,
            transaction_id,
            mch_id,
            out_trade_no,
        })
    }
}

fn non_empty_optional(value: Option<String>, field: &str) -> Result<Option<String>> {
    match value {
        Some(v) if v.trim().is_empty() => {
            Err(Error::InvalidParameter(format!("{field} 不能为空字符串")))
        }
        other => Ok(other),
    }
}

/// 支付后获取 Unionid 的响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPaidUnionidResponse {
    #[serde(default)]
    pub unionid: Option<String>,
}

impl GetPaidUnionidResponse {
    pub fn unionid(&self) -> Option<&str> {
        self.unionid.as_deref()
    }
}

impl User {
    /// 支付后获取 Unionid (getPaidUnionid)
    ///
    /// 用户支付完成后，获取该用户的 UnionId，无需用户授权。
    /// 调用前需要用户完成支付，且在支付后的五分钟内有效。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/user-info/basic-info/api_getpaidunionid.html)
    #[instrument(skip(self, args))]
    pub async fn get_paid_unionid(
        &self,
        args: GetPaidUnionidArgs,
    ) -> Result<GetPaidUnionidResponse> {
        debug!("get paid unionid args: {:?}", args);

        let mut query = serde_json::json!({
            "access_token": self.client.token().await?,
            "openid": args.openid,
        });
        if let Some(value) = args.transaction_id {
            query["transaction_id"] = serde_json::Value::String(value);
        }
        if let Some(value) = args.mch_id {
            query["mch_id"] = serde_json::Value::String(value);
        }
        if let Some(value) = args.out_trade_no {
            query["out_trade_no"] = serde_json::Value::String(value);
        }

        let request = RequestBuilder::new(constants::GET_PAID_UNIONID_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let response = self.client.core.client.execute(request).await?;
        debug!("get paid unionid response: {:#?}", response);
        response.to_json()
    }
}
