use super::{Qr, QrCode};
use crate::constants;
use crate::new_type::PagePath;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 获取小程序二维码的参数 (createQRCode)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQrCodeArgs {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<i16>,
}

/// 获取小程序二维码参数构建器
#[derive(Debug, Default)]
pub struct CreateQrCodeArgsBuilder {
    path: Option<String>,
    width: Option<i16>,
}

impl CreateQrCodeArgs {
    pub fn builder() -> CreateQrCodeArgsBuilder {
        CreateQrCodeArgsBuilder::new()
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn width(&self) -> Option<i16> {
        self.width
    }
}

impl CreateQrCodeArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 二维码宽度，单位 px，最小 280px，最大 1280px，默认 430
    pub fn width(mut self, width: i16) -> Self {
        self.width = Some(width);
        self
    }

    pub fn build(self) -> Result<CreateQrCodeArgs> {
        let path = self
            .path
            .ok_or_else(|| Error::InvalidParameter("小程序页面路径不能为空".to_string()))?;
        if path.len() > 128 {
            return Err(Error::InvalidParameter(
                "页面路径最大长度 128 个字符".to_string(),
            ));
        }
        let path = PagePath::try_from(path)?.into_inner();

        if let Some(width) = self.width
            && !(280..=1280).contains(&width)
        {
            return Err(Error::InvalidParameter(
                "width 范围应为 280-1280".to_string(),
            ));
        }

        Ok(CreateQrCodeArgs {
            path,
            width: self.width,
        })
    }
}

impl Qr {
    /// 获取小程序二维码 (createQRCode)
    ///
    /// 适用于需要的码数量较少的业务场景。通过该接口生成的小程序码，永久有效，有数量限制。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/qrcode-link/qr-code/api_createqrcode.html)
    pub async fn create_qr_code(&self, args: CreateQrCodeArgs) -> Result<QrCode> {
        debug!("create qr code args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::CREATE_QR_CODE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let response = self.client.core.client.execute(request).await?;
        debug!("create qr code response: {:#?}", response);
        let buffer = response.to_raw()?;

        if let Ok(text) = std::str::from_utf8(&buffer) {
            let trimmed = text.trim_start();
            if trimmed.starts_with('{') {
                let value: serde_json::Value = serde_json::from_str(trimmed)?;
                let errcode = value.get("errcode").and_then(|v| v.as_i64()).unwrap_or(0);
                let errmsg = value
                    .get("errmsg")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                if errcode != 0 {
                    return Err(Error::InternalServer(format!(
                        "wechat api error (errcode={errcode}): {errmsg}"
                    )));
                }
            }
        }

        Ok(QrCode { buffer })
    }
}
