//! 多媒体内容安全识别模块
//!
//! 异步校验图片/音频是否含有违法违规内容（2.0 版本）
//!
//! # 主要功能
//!
//! - 图片内容安全检测（jpg, jpeg, png, bmp, gif）
//! - 音频内容安全检测（mp3, aac, ac3, wma, flac, vorbis, opus, wav）
//! - 多场景检测支持（资料、评论、论坛、社交日志）
//!
//! # 使用场景
//!
//! 适用于需要检测用户上传多媒体内容的场景：
//!
//! - 用户头像、背景图
//! - 评论配图、语音
//! - 论坛帖子图片/音频
//! - 社交动态图片
//!
//! # 注意事项
//!
//! - 单个 appId 调用上限：2000 次/分钟，200,000 次/天
//! - 单个文件大小不超过 10M
//! - 结果为异步返回，30 分钟内推送到消息接收服务器
//!
//! # 快速开始
//!
//! ```no_run
//! use wechat_minapp::WechatMinapp;
//! use wechat_minapp::minapp_security::{MinappSecurity, MediaSecCheckArgs, MediaCheckType};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = WechatMinapp::new("app_id", "secret");
//!     let security = MinappSecurity::new(client);
//!
//!     let args = MediaSecCheckArgs::builder()
//!         .media_url("https://example.com/image.jpg")
//!         .media_type(MediaCheckType::Image)
//!         .scene(Scene::Profile)
//!         .openid("user_openid")
//!         .build()?;
//!
//!     let result = security.media_check_async(&args).await?;
//!     println!("trace_id: {:?}", result.trace_id);
//!
//!     Ok(())
//! }
//! ```

use super::{Label, MinappSecurity, Scene, Suggest};
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 多媒体检测类型
///
/// # 示例
///
/// ```
/// use wechat_minapp::minapp_security::MediaCheckType;
///
/// assert_eq!(MediaCheckType::Audio as u8, 1);
/// assert_eq!(MediaCheckType::Image as u8, 2);
/// ```
#[derive(Debug, Serialize, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum MediaCheckType {
    /// 音频
    Audio = 1,
    /// 图片
    Image = 2,
}

impl MediaCheckType {
    /// 从数值创建多媒体类型
    pub fn from_value(value: u8) -> Option<Self> {
        match value {
            1 => Some(MediaCheckType::Audio),
            2 => Some(MediaCheckType::Image),
            _ => None,
        }
    }

    /// 获取类型描述
    pub fn description(&self) -> &'static str {
        match self {
            MediaCheckType::Audio => "音频",
            MediaCheckType::Image => "图片",
        }
    }

    /// 检查是否为音频类型
    pub fn is_audio(&self) -> bool {
        matches!(self, MediaCheckType::Audio)
    }

    /// 检查是否为图片类型
    pub fn is_image(&self) -> bool {
        matches!(self, MediaCheckType::Image)
    }
}

/// 多媒体内容安全检测请求参数
///
/// # 字段说明
///
/// - `media_url`: 要检测的图片或音频的 URL
/// - `media_type`: 多媒体类型（1 音频，2 图片）
/// - `version`: 接口版本号，2.0 版本固定为 2
/// - `scene`: 场景枚举值
/// - `openid`: 用户 openid（用户需在近两小时访问过小程序）
///
/// # 支持的格式
///
/// - **图片**: jpg, jpeg, png, bmp, gif（取首帧）
/// - **音频**: mp3, aac, ac3, wma, flac, vorbis, opus, wav
#[derive(Debug, Serialize, Clone)]
pub struct MediaSecCheckArgs {
    /// 要检测的图片或音频的 url
    pub media_url: String,
    /// 多媒体类型（1:音频; 2:图片）
    pub media_type: MediaCheckType,
    /// 接口版本号，2.0 版本为固定值 2
    pub version: u32,
    /// 场景枚举值（1 资料；2 评论；3 论坛；4 社交日志）
    pub scene: Scene,
    /// 用户的 openid
    pub openid: String,
}

/// MediaSecCheckArgs 构建器
#[derive(Debug, Default)]
pub struct MediaSecCheckArgsBuilder {
    media_url: Option<String>,
    media_type: Option<MediaCheckType>,
    scene: Option<Scene>,
    openid: Option<String>,
}

impl MediaSecCheckArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置多媒体文件 URL
    pub fn media_url(mut self, media_url: impl Into<String>) -> Self {
        self.media_url = Some(media_url.into());
        self
    }

    /// 设置多媒体类型
    pub fn media_type(mut self, media_type: MediaCheckType) -> Self {
        self.media_type = Some(media_type);
        self
    }

    /// 设置检测场景
    pub fn scene(mut self, scene: Scene) -> Self {
        self.scene = Some(scene);
        self
    }

    /// 设置用户 openid
    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    /// 构建 MediaSecCheckArgs，验证必填字段
    pub fn build(self) -> Result<MediaSecCheckArgs> {
        let media_url = self
            .media_url
            .ok_or_else(|| Error::InvalidParameter("media_url 是必填参数".to_string()))?;

        let media_type = self
            .media_type
            .ok_or_else(|| Error::InvalidParameter("media_type 是必填参数".to_string()))?;

        let scene = self
            .scene
            .ok_or_else(|| Error::InvalidParameter("scene 是必填参数".to_string()))?;

        let openid = self
            .openid
            .ok_or_else(|| Error::InvalidParameter("openid 是必填参数".to_string()))?;

        // URL 基本格式校验
        if !media_url.starts_with("http://") && !media_url.starts_with("https://") {
            return Err(Error::InvalidParameter(
                "media_url 必须以 http:// 或 https:// 开头".to_string(),
            ));
        }

        Ok(MediaSecCheckArgs {
            media_url,
            media_type,
            version: 2,
            scene,
            openid,
        })
    }
}

impl MediaSecCheckArgs {
    /// 创建构建器
    pub fn builder() -> MediaSecCheckArgsBuilder {
        MediaSecCheckArgsBuilder::new()
    }

    /// 快速创建参数
    pub fn new(
        media_url: impl Into<String>,
        media_type: MediaCheckType,
        scene: Scene,
        openid: impl Into<String>,
    ) -> Self {
        Self {
            media_url: media_url.into(),
            media_type,
            version: 2,
            scene,
            openid: openid.into(),
        }
    }

    /// 验证参数是否有效
    pub fn validate(&self) -> Result<()> {
        if self.media_url.is_empty() {
            return Err(Error::InvalidParameter(
                "media_url 不能为空".to_string(),
            ));
        }

        if !self.media_url.starts_with("http://") && !self.media_url.starts_with("https://") {
            return Err(Error::InvalidParameter(
                "media_url 必须以 http:// 或 https:// 开头".to_string(),
            ));
        }

        if self.openid.is_empty() {
            return Err(Error::InvalidParameter("openid 不能为空".to_string()));
        }

        if self.version != 2 {
            return Err(Error::InvalidParameter(
                "version 必须为 2（2.0 版本）".to_string(),
            ));
        }

        Ok(())
    }

    /// 检查是否为图片检测
    pub fn is_image(&self) -> bool {
        self.media_type.is_image()
    }

    /// 检查是否为音频检测
    pub fn is_audio(&self) -> bool {
        self.media_type.is_audio()
    }
}

/// 详细检测结果
///
/// 对应异步推送结果中的 detail 字段
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MediaDetailResult {
    /// 检测策略
    pub strategy: String,
    /// 错误码，仅当该值为 0 时，该项结果有效
    pub errcode: i32,
    /// 建议
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggest: Option<Suggest>,
    /// 命中标签枚举值
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
    /// 命中的自定义关键词
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    /// 0-100，置信度
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prob: Option<f64>,
}

/// 综合检测结果
///
/// 对应异步推送结果中的 result 字段
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MediaResult {
    /// 建议
    pub suggest: Suggest,
    /// 命中标签枚举值
    pub label: Label,
}

/// 多媒体内容安全检测响应
///
/// 接口同步返回的结果，仅包含 trace_id 用于匹配异步推送结果。
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MediaSecCheckResult {
    /// 错误码
    pub errcode: i32,
    /// 错误信息
    pub errmsg: String,
    /// 唯一请求标识，标记单次请求，用于匹配异步推送结果
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

impl MediaSecCheckResult {
    /// 检查请求是否成功（errcode 为 0）
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

/// 异步推送检测结果
///
/// 微信服务器异步推送到消息接收服务器的完整检测结果。
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MediaSecCheckAsyncResult {
    /// 错误码
    pub errcode: i32,
    /// 错误信息
    pub errmsg: String,
    /// 详细检测结果
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Vec<MediaDetailResult>>,
    /// 综合结果
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<MediaResult>,
    /// 唯一请求标识
    pub trace_id: String,
}

impl MediaSecCheckAsyncResult {
    /// 检查请求是否成功
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }

    /// 获取综合建议
    pub fn get_suggest(&self) -> Option<&Suggest> {
        self.result.as_ref().map(|r| &r.suggest)
    }

    /// 获取综合标签
    pub fn get_label(&self) -> Option<&Label> {
        self.result.as_ref().map(|r| &r.label)
    }

    /// 检查是否通过
    pub fn is_pass(&self) -> bool {
        self.get_suggest().map(|s| s.is_pass()).unwrap_or(false)
    }

    /// 检查是否有风险
    pub fn is_risky(&self) -> bool {
        self.get_suggest().map(|s| s.is_risky()).unwrap_or(false)
    }

    /// 检查是否需要审核
    pub fn needs_review(&self) -> bool {
        self.get_suggest()
            .map(|s| s.needs_review())
            .unwrap_or(false)
    }

    /// 获取有效的详细检测结果（errcode 为 0 的项）
    pub fn get_valid_details(&self) -> Vec<&MediaDetailResult> {
        self.detail
            .as_ref()
            .map(|details| details.iter().filter(|d| d.errcode == 0).collect())
            .unwrap_or_default()
    }
}

impl MinappSecurity {
    /// 多媒体内容安全识别（异步）
    ///
    /// 异步校验图片/音频是否含有违法违规内容。检测结果在 30 分钟内
    /// 推送到消息接收服务器，可通过 trace_id 匹配异步推送结果。
    ///
    /// # 参数
    ///
    /// - `args`: 多媒体检测参数
    ///
    /// # 返回
    ///
    /// 成功返回 `Ok(MediaSecCheckResult)`，包含 trace_id
    ///
    /// # 频率限制
    ///
    /// - 2000 次/分钟
    /// - 200,000 次/天
    /// - 文件大小不超过 10M
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use wechat_minapp::WechatMinapp;
    /// use wechat_minapp::minapp_security::{MinappSecurity, MediaSecCheckArgs, MediaCheckType, Scene};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = WechatMinapp::new("app_id", "secret");
    ///     let security = MinappSecurity::new(client);
    ///
    ///     let args = MediaSecCheckArgs::builder()
    ///         .media_url("https://example.com/test.jpg")
    ///         .media_type(MediaCheckType::Image)
    ///         .scene(Scene::Comment)
    ///         .openid("user_openid")
    ///         .build()?;
    ///
    ///     let result = security.media_check_async(&args).await?;
    ///     println!("trace_id: {:?}", result.trace_id);
    ///
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # API 文档
    ///
    /// [多媒体内容安全识别](https://developers.weixin.qq.com/miniprogram/dev/server/API/sec-center/sec-check/api_mediacheckasync.html)
    pub async fn media_check_async(&self, args: &MediaSecCheckArgs) -> Result<MediaSecCheckResult> {
        debug!("media_check_async args: {:?}", &args);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(MediaSecCheckArgs {
            media_url: args.media_url.clone(),
            media_type: args.media_type,
            version: args.version,
            scene: args.scene,
            openid: args.openid.clone(),
        })?;

        let request = RequestBuilder::new(constants::MEDIA_CHECK_ASYNC_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        debug!("response: {:#?}", response);
        response.to_json::<MediaSecCheckResult>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minapp_security::Scene;

    #[test]
    fn test_args_builder() {
        let args = MediaSecCheckArgs::builder()
            .media_url("https://example.com/test.jpg")
            .media_type(MediaCheckType::Image)
            .scene(Scene::Comment)
            .openid("test_openid")
            .build()
            .unwrap();

        assert_eq!(args.media_url, "https://example.com/test.jpg");
        assert_eq!(args.media_type, MediaCheckType::Image);
        assert_eq!(args.version, 2);
        assert_eq!(args.scene, Scene::Comment);
        assert_eq!(args.openid, "test_openid");
    }

    #[test]
    fn test_args_builder_missing_params() {
        // 缺少 media_url
        let result = MediaSecCheckArgs::builder()
            .media_type(MediaCheckType::Audio)
            .scene(Scene::Forum)
            .openid("openid")
            .build();
        assert!(result.is_err());

        // 缺少 media_type
        let result = MediaSecCheckArgs::builder()
            .media_url("https://example.com/a.mp3")
            .scene(Scene::Forum)
            .openid("openid")
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_args_validate_url() {
        // 非 http/https 开头
        let result = MediaSecCheckArgs::builder()
            .media_url("ftp://example.com/a.jpg")
            .media_type(MediaCheckType::Image)
            .scene(Scene::Profile)
            .openid("openid")
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_media_type_enum() {
        assert_eq!(MediaCheckType::from_value(1), Some(MediaCheckType::Audio));
        assert_eq!(MediaCheckType::from_value(2), Some(MediaCheckType::Image));
        assert_eq!(MediaCheckType::from_value(3), None);
        assert_eq!(MediaCheckType::Audio.description(), "音频");
        assert_eq!(MediaCheckType::Image.description(), "图片");
        assert!(MediaCheckType::Audio.is_audio());
        assert!(MediaCheckType::Image.is_image());
    }

    #[test]
    fn test_media_sec_check_result() {
        let json = r#"
        {
            "errcode": 0,
            "errmsg": "ok",
            "trace_id": "test_trace_id"
        }"#;

        let result: MediaSecCheckResult = serde_json::from_str(json).unwrap();
        assert!(result.is_success());
        assert_eq!(result.trace_id, Some("test_trace_id".to_string()));
    }

    #[test]
    fn test_async_result_parsing() {
        let json = r#"
        {
            "errcode": 0,
            "errmsg": "ok",
            "detail": [
                {
                    "strategy": "content_model",
                    "errcode": 0,
                    "suggest": "pass",
                    "label": 100,
                    "prob": 95.0
                }
            ],
            "result": {
                "suggest": "pass",
                "label": 100
            },
            "trace_id": "async_trace_id"
        }"#;

        let result: MediaSecCheckAsyncResult = serde_json::from_str(json).unwrap();
        assert!(result.is_success());
        assert!(result.is_pass());
        assert!(!result.is_risky());
        assert_eq!(result.trace_id, "async_trace_id");
        assert_eq!(result.get_valid_details().len(), 1);
    }

    #[test]
    fn test_async_result_risky() {
        let json = r#"
        {
            "errcode": 0,
            "errmsg": "ok",
            "detail": [
                {
                    "strategy": "content_model",
                    "errcode": 0,
                    "suggest": "risky",
                    "label": 20002,
                    "prob": 98.5
                }
            ],
            "result": {
                "suggest": "risky",
                "label": 20002
            },
            "trace_id": "trace123"
        }"#;

        let result: MediaSecCheckAsyncResult = serde_json::from_str(json).unwrap();
        assert!(result.is_risky());
        assert!(!result.is_pass());
        assert!(!result.needs_review());
    }
}
