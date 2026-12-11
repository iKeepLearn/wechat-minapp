//! 素材管理模块
//!
//! 提供微信服务号素材管理相关 API
//! [官方文档 - 素材管理](https://developers.weixin.qq.com/doc/service/api/material)

use crate::WechatMp;
use crate::constants;
use http::Method;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::build_multipart_request;
use wechat_core::utils::{MultipartField, RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

// ========================================
// 媒体类型枚举
// ========================================

/// 媒体文件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    /// 图片
    Image,
    /// 语音
    Voice,
    /// 视频
    Video,
    /// 缩略图
    Thumb,
    /// 图文
    News,
}

impl MediaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            MediaType::Image => "image",
            MediaType::Voice => "voice",
            MediaType::Video => "video",
            MediaType::Thumb => "thumb",
            MediaType::News => "news",
        }
    }
}

// ========================================
// 临时素材
// ========================================

/// 新增临时素材响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TempMediaUploadResponse {
    /// 媒体文件类型
    pub r#type: String,
    /// 媒体文件标识
    pub media_id: String,
    /// 上传时间戳
    pub created_at: i64,
}

/// 获取临时素材 - 视频类型响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TempVideoResponse {
    pub errcode: i32,
    pub errmsg: String,
    /// 视频消息素材下载地址
    #[serde(default)]
    pub video_url: Option<String>,
}

impl TempVideoResponse {
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

// ========================================
// 永久素材
// ========================================

/// 上传永久素材响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermanentMaterialResponse {
    /// 新增的永久素材 media_id
    pub media_id: String,
    /// 图片素材 URL（仅图片返回）
    #[serde(default)]
    pub url: Option<String>,
}

/// 上传视频永久素材请求的 description 字段
#[derive(Debug, Clone, Serialize)]
struct VideoDescription {
    title: String,
    introduction: String,
}

/// 上传永久素材参数
#[derive(Debug, Clone)]
pub struct AddMaterialArgs {
    /// 媒体类型
    pub r#type: MediaType,
    /// 文件名字
    pub filename: String,
    /// 文件内容类型
    pub content_type: String,
    /// 文件数据
    pub data: Vec<u8>,
    /// 视频标题（仅 video 类型需要）
    pub title: Option<String>,
    /// 视频简介（仅 video 类型需要）
    pub introduction: Option<String>,
}

impl AddMaterialArgs {
    pub fn new(
        r#type: MediaType,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        data: Vec<u8>,
    ) -> Self {
        Self {
            r#type,
            filename: filename.into(),
            content_type: content_type.into(),
            data,
            title: None,
            introduction: None,
        }
    }

    pub fn with_video_info(
        mut self,
        title: impl Into<String>,
        introduction: impl Into<String>,
    ) -> Self {
        self.title = Some(title.into());
        self.introduction = Some(introduction.into());
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.filename.is_empty() {
            return Err(Error::InvalidParameter("filename 不能为空".to_string()));
        }
        if self.content_type.is_empty() {
            return Err(Error::InvalidParameter("content_type 不能为空".to_string()));
        }
        if self.data.is_empty() {
            return Err(Error::InvalidParameter("文件数据不能为空".to_string()));
        }
        if matches!(self.r#type, MediaType::Video) {
            if self.title.is_none() || self.introduction.is_none() {
                return Err(Error::InvalidParameter(
                    "视频素材必须提供 title 和 introduction".to_string(),
                ));
            }
        }
        Ok(())
    }
}

/// 图文素材文章项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsArticle {
    /// 图文消息的标题
    pub title: String,
    /// 图文消息的封面图片素材 id
    pub thumb_media_id: String,
    /// 是否显示封面，0 为不显示，1 为显示
    #[serde(default)]
    pub show_cover_pic: Option<i32>,
    /// 作者
    #[serde(default)]
    pub author: Option<String>,
    /// 图文消息的摘要
    #[serde(default)]
    pub digest: Option<String>,
    /// 图文消息的具体内容
    #[serde(default)]
    pub content: Option<String>,
    /// 图文页的 URL
    #[serde(default)]
    pub url: Option<String>,
    /// 图文消息的原文地址
    #[serde(default)]
    pub content_source_url: Option<String>,
    /// 图文消息的封面 URL
    #[serde(default)]
    pub thumb_url: Option<String>,
}

/// 获取永久素材 - 图文素材响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsMaterialResponse {
    /// 图文消息内容
    pub news_item: Vec<NewsArticle>,
}

/// 获取永久素材 - 视频素材响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoMaterialResponse {
    /// 视频标题
    #[serde(default)]
    pub title: Option<String>,
    /// 视频描述
    #[serde(default)]
    pub description: Option<String>,
    /// 视频下载地址
    #[serde(default)]
    pub down_url: Option<String>,
}

/// 上传图片（发表内容中使用）响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadImgResponse {
    /// 图片 URL
    pub url: String,
}

/// 删除永久素材请求体
#[derive(Debug, Clone, Serialize)]
struct DeleteMaterialBody {
    media_id: String,
}

// ========================================
// 素材列表
// ========================================

/// 获取素材列表请求参数
#[derive(Debug, Clone)]
pub struct BatchGetMaterialArgs {
    /// 素材的类型
    pub r#type: MediaType,
    /// 偏移位置，0 表示从第一个素材返回
    pub offset: i32,
    /// 返回素材的数量，取值在 1 到 20 之间
    pub count: i32,
}

impl BatchGetMaterialArgs {
    pub fn new(r#type: MediaType, offset: i32, count: i32) -> Self {
        Self {
            r#type,
            offset,
            count,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.count < 1 || self.count > 20 {
            return Err(Error::InvalidParameter(
                "count 必须在 1-20 之间".to_string(),
            ));
        }
        if self.offset < 0 {
            return Err(Error::InvalidParameter("offset 不能小于 0".to_string()));
        }
        Ok(())
    }
}

/// 素材列表项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialItem {
    /// 消息 ID
    pub media_id: String,
    /// 更新日期
    pub update_time: i64,
    /// 图文消息内容（仅图文素材）
    #[serde(default)]
    pub content: Option<MaterialContent>,
    /// 素材名称（图片/语音/视频）
    #[serde(default)]
    pub name: Option<String>,
    /// 素材 URL（图片/语音/视频）
    #[serde(default)]
    pub url: Option<String>,
}

/// 素材内容（图文）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialContent {
    /// 图文消息内的文章
    pub news_item: Vec<NewsArticle>,
}

/// 获取素材列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchGetMaterialResponse {
    /// 该类型的素材总数
    pub total_count: i32,
    /// 本次调用获取的素材数量
    pub item_count: i32,
    /// 素材列表
    #[serde(default)]
    pub item: Vec<MaterialItem>,
}

// ========================================
// 素材总数
// ========================================

/// 获取素材总数响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialCountResponse {
    /// 语音总数量
    pub voice_count: i32,
    /// 视频总数量
    pub video_count: i32,
    /// 图片总数量
    pub image_count: i32,
    /// 图文总数量
    pub news_count: i32,
}

// ========================================
// Material 客户端
// ========================================

/// 素材管理客户端
pub struct Material {
    pub client: WechatMp,
}

impl Material {
    pub fn new(client: WechatMp) -> Self {
        Material { client }
    }

    // ========================================
    // 临时素材
    // ========================================

    /// 新增临时素材
    ///
    /// 上传临时多媒体文件，媒体文件在微信后台保存时间为 3 天。
    pub async fn upload_temp_media(
        &self,
        media_type: MediaType,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        data: Vec<u8>,
    ) -> Result<TempMediaUploadResponse> {
        let filename = filename.into();
        let content_type = content_type.into();
        debug!(
            "upload temp media type: {}, filename: {}, size: {}",
            media_type.as_str(),
            filename,
            data.len()
        );

        if filename.is_empty() {
            return Err(Error::InvalidParameter("filename 不能为空".to_string()));
        }
        if data.is_empty() {
            return Err(Error::InvalidParameter("文件数据不能为空".to_string()));
        }
        if matches!(media_type, MediaType::News) {
            return Err(Error::InvalidParameter(
                "临时素材不支持 news 类型".to_string(),
            ));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "type": media_type.as_str(),
        });

        let fields = [MultipartField::new("media", data)
            .filename(filename)
            .content_type(content_type)];

        let request = build_multipart_request(
            constants::MP_MEDIA_UPLOAD_TEMP_END_POINT,
            Method::POST,
            None,
            Some(query),
            &fields,
        )?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<TempMediaUploadResponse>()
    }

    /// 获取临时素材（返回原始字节）
    ///
    /// 图片/语音/缩略图类型直接返回文件字节流。
    /// 视频类型使用 `get_temp_media_video()` 获取 JSON 响应。
    pub async fn get_temp_media(&self, media_id: &str) -> Result<Vec<u8>> {
        debug!("get temp media media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "media_id": media_id,
        });

        let request = RequestBuilder::new(constants::MP_MEDIA_GET_TEMP_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_raw()
    }

    /// 获取临时视频素材（返回 JSON 响应，含 video_url）
    pub async fn get_temp_media_video(&self, media_id: &str) -> Result<TempVideoResponse> {
        debug!("get temp video media media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "media_id": media_id,
        });

        let request = RequestBuilder::new(constants::MP_MEDIA_GET_TEMP_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<TempVideoResponse>()
    }

    /// 获取高清语音素材（返回原始字节，speex 格式，16K 采样率）
    pub async fn get_hd_voice(&self, media_id: &str) -> Result<Vec<u8>> {
        debug!("get hd voice media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "media_id": media_id,
        });

        let request = RequestBuilder::new(constants::MP_MEDIA_GET_HD_VOICE_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_raw()
    }

    // ========================================
    // 永久素材
    // ========================================

    /// 上传永久素材
    ///
    /// 新增图片/语音/视频等类型的永久素材。
    pub async fn add_material(&self, args: AddMaterialArgs) -> Result<PermanentMaterialResponse> {
        debug!(
            "add material type: {}, filename: {}, size: {}",
            args.r#type.as_str(),
            args.filename,
            args.data.len()
        );

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "type": args.r#type.as_str(),
        });

        let mut fields = Vec::with_capacity(2);

        if matches!(args.r#type, MediaType::Video) {
            let description = VideoDescription {
                title: args.title.unwrap_or_default(),
                introduction: args.introduction.unwrap_or_default(),
            };

            fields.push(MultipartField::new(
                "description",
                serde_json::to_string(&description)?,
            ));
        }

        fields.push(
            MultipartField::new("media", args.data)
                .filename(args.filename)
                .content_type(args.content_type),
        );

        let request = build_multipart_request(
            constants::MP_MATERIAL_ADD_END_POINT,
            Method::POST,
            None,
            Some(query),
            &fields,
        )?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<PermanentMaterialResponse>()
    }

    /// 获取永久图文素材
    pub async fn get_news_material(&self, media_id: &str) -> Result<NewsMaterialResponse> {
        debug!("get news material media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "media_id": media_id,
        });

        let request = RequestBuilder::new(constants::MP_MATERIAL_GET_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<NewsMaterialResponse>()
    }

    /// 获取永久视频素材
    pub async fn get_video_material(&self, media_id: &str) -> Result<VideoMaterialResponse> {
        debug!("get video material media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "media_id": media_id,
        });

        let request = RequestBuilder::new(constants::MP_MATERIAL_GET_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<VideoMaterialResponse>()
    }

    /// 获取永久素材（返回原始字节，适用于图片/语音/缩略图等二进制素材）
    pub async fn get_raw_material(&self, media_id: &str) -> Result<Vec<u8>> {
        debug!("get raw material media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "media_id": media_id,
        });

        let request = RequestBuilder::new(constants::MP_MATERIAL_GET_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_raw()
    }

    /// 删除永久素材
    pub async fn delete_material(&self, media_id: &str) -> Result<()> {
        debug!("delete material media_id: {}", media_id);

        if media_id.is_empty() {
            return Err(Error::InvalidParameter("media_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(DeleteMaterialBody {
            media_id: media_id.to_string(),
        })?;

        let request = RequestBuilder::new(constants::MP_MATERIAL_DELETE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    // ========================================
    // 素材列表
    // ========================================

    /// 获取素材列表
    pub async fn batch_get_material(
        &self,
        args: BatchGetMaterialArgs,
    ) -> Result<BatchGetMaterialResponse> {
        debug!(
            "batch get material type: {}, offset: {}, count: {}",
            args.r#type.as_str(),
            args.offset,
            args.count
        );

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "type": args.r#type.as_str(),
            "offset": args.offset,
            "count": args.count,
        });

        let request = RequestBuilder::new(constants::MP_MATERIAL_BATCH_GET_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<BatchGetMaterialResponse>()
    }

    // ========================================
    // 素材总数
    // ========================================

    /// 获取素材总数
    pub async fn get_material_count(&self) -> Result<MaterialCountResponse> {
        debug!("get material count");

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let request = RequestBuilder::new(constants::MP_MATERIAL_GET_COUNT_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<MaterialCountResponse>()
    }

    // ========================================
    // 上传图片（发表内容）
    // ========================================

    /// 上传图文消息内的图片
    ///
    /// 上传图片到微信服务器，返回图片 URL，用于图文消息正文内的图片。
    pub async fn upload_img(
        &self,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        data: Vec<u8>,
    ) -> Result<UploadImgResponse> {
        let filename = filename.into();
        debug!("upload img filename: {}, size: {}", filename, data.len());

        if filename.is_empty() {
            return Err(Error::InvalidParameter("filename 不能为空".to_string()));
        }
        if data.is_empty() {
            return Err(Error::InvalidParameter("图片数据不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let fields = [MultipartField::new("media", data)
            .filename(filename)
            .content_type(content_type)];

        let request = build_multipart_request(
            constants::MP_MEDIA_UPLOAD_IMG_END_POINT,
            Method::POST,
            None,
            Some(query),
            &fields,
        )?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<UploadImgResponse>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_type_as_str() {
        assert_eq!(MediaType::Image.as_str(), "image");
        assert_eq!(MediaType::Voice.as_str(), "voice");
        assert_eq!(MediaType::Video.as_str(), "video");
        assert_eq!(MediaType::Thumb.as_str(), "thumb");
        assert_eq!(MediaType::News.as_str(), "news");
    }

    #[test]
    fn test_temp_video_response() {
        let json = r#"{"errcode":0,"errmsg":"ok","video_url":"http://example.com/video.mp4"}"#;
        let resp: TempVideoResponse = serde_json::from_str(json).unwrap();
        assert!(resp.is_success());
        assert_eq!(
            resp.video_url.as_deref(),
            Some("http://example.com/video.mp4")
        );
    }

    #[test]
    fn test_news_article_deserialize() {
        let json = r#"{
            "title": "测试标题",
            "thumb_media_id": "media_id_123",
            "show_cover_pic": 1,
            "author": "作者",
            "digest": "摘要",
            "content": "<p>内容</p>",
            "url": "http://example.com/1",
            "content_source_url": "http://source.com/1",
            "thumb_url": "http://thumb.com/1.jpg"
        }"#;
        let article: NewsArticle = serde_json::from_str(json).unwrap();
        assert_eq!(article.title, "测试标题");
        assert_eq!(article.thumb_media_id, "media_id_123");
        assert_eq!(article.show_cover_pic, Some(1));
        assert_eq!(article.author.as_deref(), Some("作者"));
    }

    #[test]
    fn test_news_material_response() {
        let json = r#"{
            "news_item": [
                {"title": "文章1", "thumb_media_id": "mid1"},
                {"title": "文章2", "thumb_media_id": "mid2"}
            ]
        }"#;
        let resp: NewsMaterialResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.news_item.len(), 2);
        assert_eq!(resp.news_item[0].title, "文章1");
    }

    #[test]
    fn test_video_material_response() {
        let json = r#"{
            "title": "视频标题",
            "description": "视频描述",
            "down_url": "http://example.com/video.mp4"
        }"#;
        let resp: VideoMaterialResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.title.as_deref(), Some("视频标题"));
        assert_eq!(
            resp.down_url.as_deref(),
            Some("http://example.com/video.mp4")
        );
    }

    #[test]
    fn test_batch_get_material_args_validate() {
        let args = BatchGetMaterialArgs::new(MediaType::Image, 0, 10);
        assert!(args.validate().is_ok());

        let args = BatchGetMaterialArgs::new(MediaType::Image, 0, 0);
        assert!(args.validate().is_err());

        let args = BatchGetMaterialArgs::new(MediaType::Image, 0, 21);
        assert!(args.validate().is_err());

        let args = BatchGetMaterialArgs::new(MediaType::Image, -1, 10);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_batch_get_material_response() {
        let json = r#"{
            "total_count": 10,
            "item_count": 2,
            "item": [
                {"media_id": "mid1", "update_time": 1234567890, "name": "img1.jpg", "url": "http://img.com/1.jpg"},
                {"media_id": "mid2", "update_time": 1234567891, "name": "img2.jpg", "url": "http://img.com/2.jpg"}
            ]
        }"#;
        let resp: BatchGetMaterialResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.total_count, 10);
        assert_eq!(resp.item_count, 2);
        assert_eq!(resp.item.len(), 2);
        assert_eq!(resp.item[0].name.as_deref(), Some("img1.jpg"));
    }

    #[test]
    fn test_material_count_response() {
        let json = r#"{
            "voice_count": 1,
            "video_count": 2,
            "image_count": 3,
            "news_count": 4
        }"#;
        let resp: MaterialCountResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.voice_count, 1);
        assert_eq!(resp.video_count, 2);
        assert_eq!(resp.image_count, 3);
        assert_eq!(resp.news_count, 4);
    }

    #[test]
    fn test_material_item_with_content() {
        let json = r#"{
            "media_id": "news_media_id",
            "update_time": 1234567890,
            "content": {
                "news_item": [
                    {"title": "图文标题", "thumb_media_id": "thumb_id"}
                ]
            }
        }"#;
        let item: MaterialItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.media_id, "news_media_id");
        assert!(item.content.is_some());
        assert_eq!(item.content.as_ref().unwrap().news_item.len(), 1);
    }
}
