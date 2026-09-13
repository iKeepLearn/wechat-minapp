//! 二维码与短链模块
//!
//! 提供微信服务号二维码生成、二维码跳转规则管理、短链转换相关 API
//! [官方文档 - 二维码](https://developers.weixin.qq.com/doc/service/api/qrcode)

use crate::WechatMp;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

// ========================================
// 二维码类型枚举
// ========================================

/// 二维码类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrCodeAction {
    /// 临时整型场景值
    QrScene,
    /// 临时字符串场景值
    QrStrScene,
    /// 永久整型场景值
    QrLimitScene,
    /// 永久字符串场景值
    QrLimitStrScene,
}

impl QrCodeAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            QrCodeAction::QrScene => "QR_SCENE",
            QrCodeAction::QrStrScene => "QR_STR_SCENE",
            QrCodeAction::QrLimitScene => "QR_LIMIT_SCENE",
            QrCodeAction::QrLimitStrScene => "QR_LIMIT_STR_SCENE",
        }
    }

    pub fn is_temporary(&self) -> bool {
        matches!(self, QrCodeAction::QrScene | QrCodeAction::QrStrScene)
    }
}

// ========================================
// 生成二维码
// ========================================

/// 生成二维码请求参数
#[derive(Debug, Clone)]
pub struct QrCodeCreateArgs {
    /// 二维码有效时间（秒），最大 2592000，仅临时二维码需要
    pub expire_seconds: Option<i64>,
    /// 二维码类型
    pub action_name: QrCodeAction,
    /// 场景值 ID（整型）
    pub scene_id: Option<i32>,
    /// 场景值 ID（字符串形式），长度 1-64
    pub scene_str: Option<String>,
}

impl QrCodeCreateArgs {
    /// 创建临时整型场景二维码
    pub fn temporary_scene(scene_id: i32, expire_seconds: i64) -> Self {
        Self {
            expire_seconds: Some(expire_seconds),
            action_name: QrCodeAction::QrScene,
            scene_id: Some(scene_id),
            scene_str: None,
        }
    }

    /// 创建临时字符串场景二维码
    pub fn temporary_str_scene(scene_str: impl Into<String>, expire_seconds: i64) -> Self {
        Self {
            expire_seconds: Some(expire_seconds),
            action_name: QrCodeAction::QrStrScene,
            scene_id: None,
            scene_str: Some(scene_str.into()),
        }
    }

    /// 创建永久整型场景二维码
    pub fn permanent_scene(scene_id: i32) -> Self {
        Self {
            expire_seconds: None,
            action_name: QrCodeAction::QrLimitScene,
            scene_id: Some(scene_id),
            scene_str: None,
        }
    }

    /// 创建永久字符串场景二维码
    pub fn permanent_str_scene(scene_str: impl Into<String>) -> Self {
        Self {
            expire_seconds: None,
            action_name: QrCodeAction::QrLimitStrScene,
            scene_id: None,
            scene_str: Some(scene_str.into()),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.action_name.is_temporary() {
            let expire = self.expire_seconds.ok_or_else(|| {
                Error::InvalidParameter("临时二维码必须设置 expire_seconds".to_string())
            })?;
            if expire <= 0 || expire > 2592000 {
                return Err(Error::InvalidParameter(
                    "expire_seconds 必须在 1-2592000 之间".to_string(),
                ));
            }
        }

        match self.action_name {
            QrCodeAction::QrScene | QrCodeAction::QrLimitScene => {
                if self.scene_id.is_none() {
                    return Err(Error::InvalidParameter(
                        "整型场景二维码必须设置 scene_id".to_string(),
                    ));
                }
                if matches!(self.action_name, QrCodeAction::QrLimitScene) {
                    let id = self.scene_id.unwrap();
                    if id < 1 || id > 100000 {
                        return Err(Error::InvalidParameter(
                            "永久二维码 scene_id 必须在 1-100000 之间".to_string(),
                        ));
                    }
                }
            }
            QrCodeAction::QrStrScene | QrCodeAction::QrLimitStrScene => {
                let s = self.scene_str.as_deref().ok_or_else(|| {
                    Error::InvalidParameter("字符串场景二维码必须设置 scene_str".to_string())
                })?;
                if s.is_empty() || s.len() > 64 {
                    return Err(Error::InvalidParameter(
                        "scene_str 长度必须在 1-64 之间".to_string(),
                    ));
                }
            }
        }

        Ok(())
    }
}

/// 生成二维码请求体（内部序列化结构）
#[derive(Debug, Serialize)]
struct QrCodeCreateBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    expire_seconds: Option<i64>,
    action_name: &'static str,
    action_info: QrCodeActionInfo,
}

#[derive(Debug, Serialize)]
struct QrCodeActionInfo {
    scene: QrCodeScene,
}

#[derive(Debug, Serialize)]
struct QrCodeScene {
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_str: Option<String>,
}

/// 生成二维码响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrCodeCreateResponse {
    /// 获取的二维码 ticket，凭借此 ticket 可以在有效时间内换取二维码
    pub ticket: String,
    /// 该二维码有效时间，以秒为单位
    #[serde(default)]
    pub expire_seconds: Option<i64>,
    /// 二维码图片解析后的地址
    pub url: String,
}

impl QrCodeCreateResponse {
    /// 获取二维码图片 URL
    pub fn qr_image_url(&self) -> String {
        let encoded = percent_encode(&self.ticket);
        format!(
            "https://mp.weixin.qq.com/cgi-bin/showqrcode?ticket={}",
            encoded
        )
    }
}

fn percent_encode(s: &str) -> String {
    let mut result = String::new();
    for byte in s.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(*byte as char);
            }
            _ => {
                result.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    result
}

// ========================================
// 二维码跳转规则
// ========================================

/// 获取二维码规则请求参数
#[derive(Debug, Clone)]
pub struct QrJumpGetArgs {
    /// 小程序的 appid（获取"扫服务号二维码打开小程序"规则才需要）
    pub appid: Option<String>,
    /// 查询类型：0-最近新增 10000 条；1-prefix 查询；2-分页查询
    pub get_type: Option<i32>,
    /// prefix 查询列表，get_type=1 时必传，最多 200 个
    pub prefix_list: Option<Vec<String>>,
    /// 页码，get_type=2 时必传，从 1 开始
    pub page_num: Option<i32>,
    /// 每页数量，get_type=2 时必传，最大 200
    pub page_size: Option<i32>,
}

impl QrJumpGetArgs {
    pub fn new() -> Self {
        Self {
            appid: None,
            get_type: None,
            prefix_list: None,
            page_num: None,
            page_size: None,
        }
    }

    pub fn with_appid(mut self, appid: impl Into<String>) -> Self {
        self.appid = Some(appid.into());
        self
    }

    pub fn with_get_type(mut self, get_type: i32) -> Self {
        self.get_type = Some(get_type);
        self
    }

    pub fn with_prefix_list(mut self, prefix_list: Vec<String>) -> Self {
        self.prefix_list = Some(prefix_list);
        self
    }

    pub fn with_page(mut self, page_num: i32, page_size: i32) -> Self {
        self.page_num = Some(page_num);
        self.page_size = Some(page_size);
        self
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(get_type) = self.get_type {
            match get_type {
                1 => {
                    if self.prefix_list.is_none() {
                        return Err(Error::InvalidParameter(
                            "get_type=1 时 prefix_list 必传".to_string(),
                        ));
                    }
                    if let Some(list) = &self.prefix_list {
                        if list.len() > 200 {
                            return Err(Error::InvalidParameter(
                                "prefix_list 最多 200 个".to_string(),
                            ));
                        }
                    }
                }
                2 => {
                    if self.page_num.is_none() || self.page_size.is_none() {
                        return Err(Error::InvalidParameter(
                            "get_type=2 时 page_num 和 page_size 必传".to_string(),
                        ));
                    }
                    if let Some(size) = self.page_size {
                        if size > 200 {
                            return Err(Error::InvalidParameter(
                                "page_size 最大为 200".to_string(),
                            ));
                        }
                    }
                }
                0 => {}
                _ => {
                    return Err(Error::InvalidParameter(
                        "get_type 只能是 0、1 或 2".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }
}

impl Default for QrJumpGetArgs {
    fn default() -> Self {
        Self::new()
    }
}

/// 二维码规则详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrJumpRule {
    /// 二维码规则
    pub prefix: String,
    /// 小程序功能页面
    pub path: String,
    /// 发布标志位，1 表示未发布，2 表示已发布
    pub state: i32,
    /// 测试范围（仅普通二维码规则返回）
    #[serde(default)]
    pub open_version: Option<i32>,
    /// 测试链接（仅普通二维码规则返回）
    #[serde(default)]
    pub debug_url: Option<Vec<String>>,
}

/// 获取二维码规则响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrJumpGetResponse {
    pub errcode: i32,
    pub errmsg: String,
    /// 二维码规则详情列表
    #[serde(default)]
    pub rule_list: Vec<QrJumpRule>,
    /// 是否已经打开二维码跳转链接设置
    #[serde(default)]
    pub qrcodejump_open: Option<i32>,
    /// 二维码规则数量
    #[serde(default)]
    pub list_size: Option<i32>,
    /// 本月还可发布的次数
    #[serde(default)]
    pub qrcodejump_pub_quota: Option<i32>,
    /// 二维码规则总数据量，用于分页查询
    #[serde(default)]
    pub total_count: Option<i32>,
}

impl QrJumpGetResponse {
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

/// 增加或修改二维码规则请求参数
#[derive(Debug, Clone)]
pub struct QrJumpAddArgs {
    /// 二维码规则
    pub prefix: String,
    /// 跳转的小程序 appid（扫服务号二维码打开小程序才需要）
    pub appid: Option<String>,
    /// 小程序功能页面
    pub path: String,
    /// 编辑标志位，0 表示新增，1 表示修改
    pub is_edit: i32,
    /// 测试范围（扫普通二维码打开小程序才需要）
    pub open_version: Option<i32>,
    /// 测试链接，至多 5 个
    pub debug_url: Option<Vec<String>>,
    /// 是否独占子规则，1 为不占用，2 为占用
    pub permit_sub_rule: Option<i32>,
}

impl QrJumpAddArgs {
    pub fn new(prefix: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            appid: None,
            path: path.into(),
            is_edit: 0,
            open_version: None,
            debug_url: None,
            permit_sub_rule: None,
        }
    }

    pub fn with_appid(mut self, appid: impl Into<String>) -> Self {
        self.appid = Some(appid.into());
        self
    }

    pub fn with_is_edit(mut self, is_edit: i32) -> Self {
        self.is_edit = is_edit;
        self
    }

    pub fn with_open_version(mut self, open_version: i32) -> Self {
        self.open_version = Some(open_version);
        self
    }

    pub fn with_debug_url(mut self, debug_url: Vec<String>) -> Self {
        self.debug_url = Some(debug_url);
        self
    }

    pub fn with_permit_sub_rule(mut self, permit_sub_rule: i32) -> Self {
        self.permit_sub_rule = Some(permit_sub_rule);
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.prefix.is_empty() {
            return Err(Error::InvalidParameter("prefix 不能为空".to_string()));
        }
        if self.path.is_empty() {
            return Err(Error::InvalidParameter("path 不能为空".to_string()));
        }
        if self.is_edit != 0 && self.is_edit != 1 {
            return Err(Error::InvalidParameter(
                "is_edit 只能是 0 或 1".to_string(),
            ));
        }
        if let Some(urls) = &self.debug_url {
            if urls.len() > 5 {
                return Err(Error::InvalidParameter(
                    "debug_url 至多 5 个".to_string(),
                ));
            }
        }
        Ok(())
    }
}

/// 删除二维码规则请求参数
#[derive(Debug, Clone)]
pub struct QrJumpDeleteArgs {
    /// 二维码规则
    pub prefix: String,
    /// 小程序 appid（删除服务号二维码规则才需要）
    pub appid: Option<String>,
}

impl QrJumpDeleteArgs {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            appid: None,
        }
    }

    pub fn with_appid(mut self, appid: impl Into<String>) -> Self {
        self.appid = Some(appid.into());
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.prefix.is_empty() {
            return Err(Error::InvalidParameter("prefix 不能为空".to_string()));
        }
        Ok(())
    }
}

// ========================================
// 短链
// ========================================

/// 长信息转短链请求参数
#[derive(Debug, Clone)]
pub struct ShortenGenArgs {
    /// 需要转换的长信息，不超过 4KB
    pub long_data: String,
    /// 过期秒数，最大值为 2592000（30 天），默认 2592000
    pub expire_seconds: i64,
}

impl ShortenGenArgs {
    pub fn new(long_data: impl Into<String>) -> Self {
        Self {
            long_data: long_data.into(),
            expire_seconds: 2592000,
        }
    }

    pub fn with_expire_seconds(mut self, expire_seconds: i64) -> Self {
        self.expire_seconds = expire_seconds;
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.long_data.is_empty() {
            return Err(Error::InvalidParameter("long_data 不能为空".to_string()));
        }
        if self.long_data.len() > 4096 {
            return Err(Error::InvalidParameter(
                "long_data 不能超过 4KB".to_string(),
            ));
        }
        if self.expire_seconds <= 0 || self.expire_seconds > 2592000 {
            return Err(Error::InvalidParameter(
                "expire_seconds 必须在 1-2592000 之间".to_string(),
            ));
        }
        Ok(())
    }
}

/// 长信息转短链响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortenGenResponse {
    pub errcode: i32,
    pub errmsg: String,
    /// 短 key，15 字节，base62 编码
    #[serde(default)]
    pub short_key: Option<String>,
}

impl ShortenGenResponse {
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

/// 短链转长信息响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortenFetchResponse {
    pub errcode: i32,
    pub errmsg: String,
    /// 长信息
    #[serde(default)]
    pub long_data: Option<String>,
    /// 创建的时间戳
    #[serde(default)]
    pub create_time: Option<i64>,
    /// 剩余的过期秒数
    #[serde(default)]
    pub expire_seconds: Option<i64>,
}

impl ShortenFetchResponse {
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

// ========================================
// QrCode 客户端
// ========================================

/// 二维码与短链客户端
pub struct QrCode {
    pub client: WechatMp,
}

impl QrCode {
    pub fn new(client: WechatMp) -> Self {
        QrCode { client }
    }

    // ========================================
    // 生成二维码
    // ========================================

    /// 创建二维码 ticket，用于生成带参数的二维码
    pub async fn create(&self, args: QrCodeCreateArgs) -> Result<QrCodeCreateResponse> {
        debug!("create qrcode action: {:?}", args.action_name);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let scene = QrCodeScene {
            scene_id: args.scene_id,
            scene_str: args.scene_str,
        };

        let body = serde_json::to_value(QrCodeCreateBody {
            expire_seconds: args.expire_seconds,
            action_name: args.action_name.as_str(),
            action_info: QrCodeActionInfo { scene },
        })?;

        let request = RequestBuilder::new(constants::MP_QRCODE_CREATE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<QrCodeCreateResponse>()
    }

    // ========================================
    // 二维码跳转规则
    // ========================================

    /// 获取已设置的二维码规则
    pub async fn get_jump_rules(&self, args: QrJumpGetArgs) -> Result<QrJumpGetResponse> {
        debug!("get qrcode jump rules");

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let mut body = serde_json::json!({});

        if let Some(appid) = &args.appid {
            body["appid"] = serde_json::Value::String(appid.clone());
        }
        if let Some(get_type) = args.get_type {
            body["get_type"] = serde_json::Value::Number(serde_json::Number::from(get_type));
        }
        if let Some(prefix_list) = &args.prefix_list {
            body["prefix_list"] = serde_json::to_value(prefix_list)?;
        }
        if let Some(page_num) = args.page_num {
            body["page_num"] = serde_json::Value::Number(serde_json::Number::from(page_num));
        }
        if let Some(page_size) = args.page_size {
            body["page_size"] = serde_json::Value::Number(serde_json::Number::from(page_size));
        }

        let request = RequestBuilder::new(constants::MP_QRCODE_JUMP_GET_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<QrJumpGetResponse>()
    }

    /// 增加或修改二维码规则
    pub async fn add_jump_rule(&self, args: QrJumpAddArgs) -> Result<()> {
        debug!("add qrcode jump rule prefix: {}", &args.prefix);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let mut body = serde_json::json!({
            "prefix": args.prefix,
            "path": args.path,
            "is_edit": args.is_edit,
        });

        if let Some(appid) = &args.appid {
            body["appid"] = serde_json::Value::String(appid.clone());
        }
        if let Some(open_version) = args.open_version {
            body["open_version"] = serde_json::Value::Number(serde_json::Number::from(open_version));
        }
        if let Some(debug_url) = &args.debug_url {
            body["debug_url"] = serde_json::to_value(debug_url)?;
        }
        if let Some(permit_sub_rule) = args.permit_sub_rule {
            body["permit_sub_rule"] =
                serde_json::Value::Number(serde_json::Number::from(permit_sub_rule));
        }

        let request = RequestBuilder::new(constants::MP_QRCODE_JUMP_ADD_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 删除已设置的二维码规则
    pub async fn delete_jump_rule(&self, args: QrJumpDeleteArgs) -> Result<()> {
        debug!("delete qrcode jump rule prefix: {}", &args.prefix);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let mut body = serde_json::json!({
            "prefix": args.prefix,
        });

        if let Some(appid) = &args.appid {
            body["appid"] = serde_json::Value::String(appid.clone());
        }

        let request = RequestBuilder::new(constants::MP_QRCODE_JUMP_DELETE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 发布已设置的二维码规则
    pub async fn publish_jump_rule(&self, prefix: &str) -> Result<()> {
        debug!("publish qrcode jump rule prefix: {}", prefix);

        if prefix.is_empty() {
            return Err(Error::InvalidParameter("prefix 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "prefix": prefix,
        });

        let request = RequestBuilder::new(constants::MP_QRCODE_JUMP_PUBLISH_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    // ========================================
    // 短链
    // ========================================

    /// 长信息转短链
    pub async fn gen_short_key(&self, args: ShortenGenArgs) -> Result<ShortenGenResponse> {
        debug!("gen short key long_data len: {}", args.long_data.len());

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "long_data": args.long_data,
            "expire_seconds": args.expire_seconds,
        });

        let request = RequestBuilder::new(constants::MP_SHORTEN_GEN_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<ShortenGenResponse>()
    }

    /// 短链转长信息
    pub async fn fetch_short_key(&self, short_key: &str) -> Result<ShortenFetchResponse> {
        debug!("fetch short key: {}", short_key);

        if short_key.is_empty() {
            return Err(Error::InvalidParameter("short_key 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "short_key": short_key,
        });

        let request = RequestBuilder::new(constants::MP_SHORTEN_FETCH_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<ShortenFetchResponse>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_code_action_as_str() {
        assert_eq!(QrCodeAction::QrScene.as_str(), "QR_SCENE");
        assert_eq!(QrCodeAction::QrStrScene.as_str(), "QR_STR_SCENE");
        assert_eq!(QrCodeAction::QrLimitScene.as_str(), "QR_LIMIT_SCENE");
        assert_eq!(QrCodeAction::QrLimitStrScene.as_str(), "QR_LIMIT_STR_SCENE");
    }

    #[test]
    fn test_qr_code_action_is_temporary() {
        assert!(QrCodeAction::QrScene.is_temporary());
        assert!(QrCodeAction::QrStrScene.is_temporary());
        assert!(!QrCodeAction::QrLimitScene.is_temporary());
        assert!(!QrCodeAction::QrLimitStrScene.is_temporary());
    }

    #[test]
    fn test_qr_code_create_args_validate() {
        let args = QrCodeCreateArgs::temporary_scene(123, 604800);
        assert!(args.validate().is_ok());

        let args = QrCodeCreateArgs::temporary_str_scene("test", 604800);
        assert!(args.validate().is_ok());

        let args = QrCodeCreateArgs::permanent_scene(100);
        assert!(args.validate().is_ok());

        let args = QrCodeCreateArgs::permanent_str_scene("test");
        assert!(args.validate().is_ok());

        // 临时二维码没有 expire_seconds
        let args = QrCodeCreateArgs {
            expire_seconds: None,
            action_name: QrCodeAction::QrScene,
            scene_id: Some(123),
            scene_str: None,
        };
        assert!(args.validate().is_err());

        // 永久二维码 scene_id 超出范围
        let args = QrCodeCreateArgs::permanent_scene(0);
        assert!(args.validate().is_err());

        let args = QrCodeCreateArgs::permanent_scene(100001);
        assert!(args.validate().is_err());

        // scene_str 长度超限
        let args = QrCodeCreateArgs::permanent_str_scene("");
        assert!(args.validate().is_err());

        let long_str = "a".repeat(65);
        let args = QrCodeCreateArgs::permanent_str_scene(long_str);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_qr_code_create_response_qr_image_url() {
        let resp = QrCodeCreateResponse {
            ticket: "test ticket".to_string(),
            expire_seconds: Some(604800),
            url: "http://weixin.qq.com/q/test".to_string(),
        };
        let url = resp.qr_image_url();
        assert!(url.contains("showqrcode"));
        assert!(url.contains("ticket="));
    }

    #[test]
    fn test_qr_jump_get_args_validate() {
        let args = QrJumpGetArgs::new();
        assert!(args.validate().is_ok());

        let args = QrJumpGetArgs::new().with_get_type(1).with_prefix_list(vec!["p1".into()]);
        assert!(args.validate().is_ok());

        let args = QrJumpGetArgs::new().with_get_type(2).with_page(1, 20);
        assert!(args.validate().is_ok());

        // get_type=1 没有 prefix_list
        let args = QrJumpGetArgs::new().with_get_type(1);
        assert!(args.validate().is_err());

        // get_type=2 没有 page
        let args = QrJumpGetArgs::new().with_get_type(2);
        assert!(args.validate().is_err());

        // get_type 非法
        let args = QrJumpGetArgs::new().with_get_type(3);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_qr_jump_add_args_validate() {
        let args = QrJumpAddArgs::new("prefix", "pages/index");
        assert!(args.validate().is_ok());

        // prefix 为空
        let args = QrJumpAddArgs::new("", "pages/index");
        assert!(args.validate().is_err());

        // is_edit 非法
        let mut args = QrJumpAddArgs::new("prefix", "pages/index");
        args.is_edit = 2;
        assert!(args.validate().is_err());

        // debug_url 超 5 个
        let urls = (0..6).map(|i| format!("url{}", i)).collect();
        let args = QrJumpAddArgs::new("prefix", "pages/index").with_debug_url(urls);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_qr_jump_delete_args_validate() {
        let args = QrJumpDeleteArgs::new("prefix");
        assert!(args.validate().is_ok());

        let args = QrJumpDeleteArgs::new("");
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_shorten_gen_args_validate() {
        let args = ShortenGenArgs::new("hello world");
        assert!(args.validate().is_ok());

        // 空数据
        let args = ShortenGenArgs::new("");
        assert!(args.validate().is_err());

        // 超 4KB
        let long_data = "a".repeat(4097);
        let args = ShortenGenArgs::new(long_data);
        assert!(args.validate().is_err());

        // expire_seconds 超限
        let args = ShortenGenArgs::new("test").with_expire_seconds(0);
        assert!(args.validate().is_err());

        let args = ShortenGenArgs::new("test").with_expire_seconds(2592001);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_shorten_gen_response() {
        let json = r#"{"errcode":0,"errmsg":"ok","short_key":"abc123"}"#;
        let resp: ShortenGenResponse = serde_json::from_str(json).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.short_key.as_deref(), Some("abc123"));
    }

    #[test]
    fn test_shorten_fetch_response() {
        let json =
            r#"{"errcode":0,"errmsg":"ok","long_data":"hello","create_time":1234567890,"expire_seconds":86400}"#;
        let resp: ShortenFetchResponse = serde_json::from_str(json).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.long_data.as_deref(), Some("hello"));
        assert_eq!(resp.create_time, Some(1234567890));
        assert_eq!(resp.expire_seconds, Some(86400));
    }

    #[test]
    fn test_qr_jump_get_response() {
        let json = r#"{
            "errcode": 0,
            "errmsg": "ok",
            "rule_list": [
                {"prefix": "p1", "path": "pages/a", "state": 2, "open_version": 3}
            ],
            "qrcodejump_open": 1,
            "list_size": 10,
            "qrcodejump_pub_quota": 100,
            "total_count": 100
        }"#;
        let resp: QrJumpGetResponse = serde_json::from_str(json).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.rule_list.len(), 1);
        assert_eq!(resp.rule_list[0].prefix, "p1");
        assert_eq!(resp.rule_list[0].state, 2);
        assert_eq!(resp.qrcodejump_open, Some(1));
    }

    #[test]
    fn test_qr_code_create_response_deserialize() {
        let json =
            r#"{"ticket":"test_ticket","expire_seconds":604800,"url":"http://weixin.qq.com/q/test"}"#;
        let resp: QrCodeCreateResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.ticket, "test_ticket");
        assert_eq!(resp.expire_seconds, Some(604800));
        assert_eq!(resp.url, "http://weixin.qq.com/q/test");
    }
}
