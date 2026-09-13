//! 标签管理模块
//!
//! 提供微信服务号用户标签管理相关 API
//! [官方文档 - 用户标签管理](https://developers.weixin.qq.com/doc/service/api/usermanage/tag)

use super::User;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};
use http::Method;

/// 标签信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    /// 标签 id
    pub id: i32,
    /// 标签名
    pub name: String,
    /// 此标签下粉丝数
    #[serde(default)]
    pub count: Option<i32>,
}

/// 创建标签请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TagCreateBody {
    tag: TagCreateInner,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TagCreateInner {
    name: String,
}

/// 创建标签请求参数
#[derive(Debug, Clone)]
pub struct TagCreateArgs {
    /// 标签名（30个字符以内）
    pub name: String,
}

impl TagCreateArgs {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.name.is_empty() {
            return Err(Error::InvalidParameter(
                "标签名不能为空".to_string(),
            ));
        }
        if self.name.chars().count() > 30 {
            return Err(Error::InvalidParameter(
                "标签名不能超过30个字符".to_string(),
            ));
        }
        Ok(())
    }
}

/// 创建标签响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagCreateResponse {
    pub tag: Tag,
}

/// 编辑标签请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagUpdateArgs {
    /// 标签 id
    pub id: i32,
    /// 标签名
    pub name: String,
}

impl TagUpdateArgs {
    pub fn new(id: i32, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
        }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.name.is_empty() {
            return Err(Error::InvalidParameter(
                "标签名不能为空".to_string(),
            ));
        }
        if self.name.chars().count() > 30 {
            return Err(Error::InvalidParameter(
                "标签名不能超过30个字符".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TagUpdateBody {
    tag: TagUpdateArgs,
}

/// 删除标签请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagDeleteArgs {
    /// 标签 id
    pub id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TagDeleteBody {
    tag: TagDeleteArgs,
}

/// 获取标签列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagListResponse {
    pub tags: Vec<Tag>,
}

/// 获取标签粉丝请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagFansArgs {
    /// 标签 id
    pub tagid: i32,
    /// 第一个拉取的 OPENID，不填默认从头开始拉取
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_openid: Option<String>,
}

/// 获取标签粉丝响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagFansResponse {
    /// 这次获取的粉丝数量
    pub count: i32,
    /// 粉丝列表
    pub data: FansData,
    /// 拉取列表最后一个用户的 openid
    pub next_openid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FansData {
    /// 粉丝 openid 列表
    pub openid: Vec<String>,
}

/// 批量打/取消标签请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchTagArgs {
    /// 粉丝 openid 列表
    pub openid_list: Vec<String>,
    /// 标签 id
    pub tagid: i32,
}

impl BatchTagArgs {
    pub fn new(tagid: i32, openid_list: Vec<String>) -> Self {
        Self {
            openid_list,
            tagid,
        }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.openid_list.is_empty() {
            return Err(Error::InvalidParameter(
                "openid_list 不能为空".to_string(),
            ));
        }
        if self.openid_list.len() > 50 {
            return Err(Error::InvalidParameter(
                "openid_list 最多50个".to_string(),
            ));
        }
        Ok(())
    }
}

/// 获取用户标签响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserTagListResponse {
    /// 被置上的标签列表
    pub tagid_list: Vec<i32>,
}

impl User {
    // ========================================
    // 标签管理
    // ========================================

    /// 创建标签
    ///
    /// 一个公众号，最多可以创建100个标签。
    pub async fn create_tag(&self, args: TagCreateArgs) -> Result<TagCreateResponse> {
        debug!("create tag args: {:?}", &args);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(TagCreateBody {
            tag: TagCreateInner { name: args.name },
        })?;

        let request = RequestBuilder::new(constants::MP_TAG_CREATE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<TagCreateResponse>()
    }

    /// 获取公众号已创建的标签
    pub async fn get_tags(&self) -> Result<TagListResponse> {
        debug!("get tags");

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let request = RequestBuilder::new(constants::MP_TAG_GET_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<TagListResponse>()
    }

    /// 编辑标签
    pub async fn update_tag(&self, args: TagUpdateArgs) -> Result<()> {
        debug!("update tag args: {:?}", &args);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(TagUpdateBody { tag: args })?;

        let request = RequestBuilder::new(constants::MP_TAG_UPDATE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 删除标签
    pub async fn delete_tag(&self, args: TagDeleteArgs) -> Result<()> {
        debug!("delete tag args: {:?}", &args);

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(TagDeleteBody { tag: args })?;

        let request = RequestBuilder::new(constants::MP_TAG_DELETE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 获取标签下粉丝列表
    pub async fn get_tag_fans(&self, args: TagFansArgs) -> Result<TagFansResponse> {
        debug!("get tag fans args: {:?}", &args);

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_TAG_FANS_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<TagFansResponse>()
    }

    /// 批量为用户打标签
    ///
    /// 标签功能目前支持公众号为用户打上最多20个标签。
    pub async fn batch_tag(&self, args: BatchTagArgs) -> Result<()> {
        debug!("batch tag args: {:?}", &args);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_TAG_BATCH_ADD_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 批量为用户取消标签
    pub async fn batch_untag(&self, args: BatchTagArgs) -> Result<()> {
        debug!("batch untag args: {:?}", &args);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_TAG_BATCH_REMOVE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 获取用户身上的标签列表
    ///
    /// # 参数
    ///
    /// - `openid`: 用户 openid
    pub async fn get_user_tags(&self, openid: &str) -> Result<UserTagListResponse> {
        debug!("get user tags openid: {}", openid);

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({ "openid": openid });

        let request = RequestBuilder::new(constants::MP_TAG_GET_USER_TAGS_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<UserTagListResponse>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tag_create_args_validate() {
        let args = TagCreateArgs::new("测试标签");
        assert!(args.validate().is_ok());

        let args = TagCreateArgs::new("");
        assert!(args.validate().is_err());

        let long_name = "a".repeat(31);
        let args = TagCreateArgs::new(long_name);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_batch_tag_args_validate() {
        let args = BatchTagArgs::new(1, vec!["o1".into(), "o2".into()]);
        assert!(args.validate().is_ok());

        let args = BatchTagArgs::new(1, vec![]);
        assert!(args.validate().is_err());

        let many: Vec<String> = (0..51).map(|i| format!("o{}", i)).collect();
        let args = BatchTagArgs::new(1, many);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_tag_deserialize() {
        let json = r#"
        {
            "tags": [
                {"id": 1, "name": "标签1", "count": 100},
                {"id": 2, "name": "标签2", "count": 200}
            ]
        }"#;

        let resp: TagListResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.tags.len(), 2);
        assert_eq!(resp.tags[0].id, 1);
        assert_eq!(resp.tags[0].name, "标签1");
        assert_eq!(resp.tags[0].count, Some(100));
    }

    #[test]
    fn test_tag_fans_response() {
        let json = r#"
        {
            "count": 2,
            "data": {"openid": ["o1", "o2"]},
            "next_openid": "o2"
        }"#;

        let resp: TagFansResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.count, 2);
        assert_eq!(resp.data.openid.len(), 2);
        assert_eq!(resp.next_openid, "o2");
    }

    #[test]
    fn test_user_tag_list_response() {
        let json = r#"{"tagid_list": [1, 2, 3]}"#;
        let resp: UserTagListResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.tagid_list, vec![1, 2, 3]);
    }
}
