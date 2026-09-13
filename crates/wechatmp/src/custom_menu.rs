//! 自定义菜单模块
//!
//! 提供微信服务号自定义菜单管理相关 API
//! [官方文档 - 自定义菜单](https://developers.weixin.qq.com/doc/service/api/custommenu)

use crate::WechatMp;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

// ========================================
// 菜单按钮
// ========================================

/// 菜单按钮
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuButton {
    /// 菜单的响应动作类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// 菜单标题
    pub name: String,
    /// 菜单 KEY 值
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// 网页链接
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 调用新增永久素材接口返回的合法 media_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
    /// 小程序的 appid
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appid: Option<String>,
    /// 小程序的页面路径
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagepath: Option<String>,
    /// 发布后获得的合法 article_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_id: Option<String>,
    /// 二级菜单结构体数组
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_button: Option<Vec<MenuButton>>,
}

impl MenuButton {
    /// 创建 click 类型按钮
    pub fn click(name: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            r#type: Some("click".to_string()),
            name: name.into(),
            key: Some(key.into()),
            url: None,
            media_id: None,
            appid: None,
            pagepath: None,
            article_id: None,
            sub_button: None,
        }
    }

    /// 创建 view 类型按钮
    pub fn view(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            r#type: Some("view".to_string()),
            name: name.into(),
            key: None,
            url: Some(url.into()),
            media_id: None,
            appid: None,
            pagepath: None,
            article_id: None,
            sub_button: None,
        }
    }

    /// 创建包含子菜单的按钮
    pub fn sub_menu(name: impl Into<String>, sub_button: Vec<MenuButton>) -> Self {
        Self {
            r#type: None,
            name: name.into(),
            key: None,
            url: None,
            media_id: None,
            appid: None,
            pagepath: None,
            article_id: None,
            sub_button: Some(sub_button),
        }
    }

    /// 创建小程序类型按钮
    pub fn miniprogram(
        name: impl Into<String>,
        url: impl Into<String>,
        appid: impl Into<String>,
        pagepath: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Some("miniprogram".to_string()),
            name: name.into(),
            key: None,
            url: Some(url.into()),
            media_id: None,
            appid: Some(appid.into()),
            pagepath: Some(pagepath.into()),
            article_id: None,
            sub_button: None,
        }
    }
}

/// 创建自定义菜单请求体
#[derive(Debug, Clone, Serialize)]
struct MenuCreateBody {
    button: Vec<MenuButton>,
}

// ========================================
// 个性化菜单匹配规则
// ========================================

/// 菜单匹配规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchRule {
    /// 用户标签的 id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_id: Option<String>,
    /// 客户端版本：IOS(1), Android(2), Others(3)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_platform_type: Option<String>,
}

impl MatchRule {
    pub fn new() -> Self {
        Self {
            tag_id: None,
            client_platform_type: None,
        }
    }

    pub fn with_tag_id(mut self, tag_id: impl Into<String>) -> Self {
        self.tag_id = Some(tag_id.into());
        self
    }

    pub fn with_client_platform(mut self, platform: impl Into<String>) -> Self {
        self.client_platform_type = Some(platform.into());
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.tag_id.is_none() && self.client_platform_type.is_none() {
            return Err(Error::InvalidParameter(
                "matchrule 至少需要一个非空字段".to_string(),
            ));
        }
        Ok(())
    }
}

impl Default for MatchRule {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建个性化菜单请求体
#[derive(Debug, Clone, Serialize)]
struct ConditionalMenuBody {
    button: Vec<MenuButton>,
    matchrule: MatchRule,
}

/// 创建个性化菜单响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionalMenuResponse {
    #[serde(default)]
    pub menuid: Option<String>,
    pub errcode: i32,
    pub errmsg: String,
}

impl ConditionalMenuResponse {
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

// ========================================
// 获取自定义菜单配置
// ========================================

/// 获取自定义菜单配置响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuGetResponse {
    /// 默认菜单信息
    pub menu: MenuInfo,
    /// 个性化菜单列表
    #[serde(default)]
    pub conditionalmenu: Option<Vec<ConditionalMenuInfo>>,
}

/// 菜单信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuInfo {
    /// 一级菜单数组
    pub button: Vec<MenuButton>,
}

/// 个性化菜单信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionalMenuInfo {
    /// 一级菜单数组
    pub button: Vec<MenuButton>,
    /// 菜单匹配规则
    pub matchrule: MatchRule,
    /// 菜单 ID
    #[serde(default)]
    pub menuid: Option<String>,
}

// ========================================
// 查询自定义菜单信息（含官网设置）
// ========================================

/// 查询自定义菜单信息响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfMenuInfoResponse {
    /// 菜单是否开启，0 代表未开启，1 代表开启
    pub is_menu_open: i32,
    /// 菜单信息
    pub selfmenu_info: SelfMenuInfo,
}

impl SelfMenuInfoResponse {
    pub fn is_menu_open(&self) -> bool {
        self.is_menu_open == 1
    }
}

/// 菜单信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfMenuInfo {
    /// 菜单按钮
    pub button: Vec<SelfMenuButton>,
}

/// 菜单按钮（官网设置/查询接口返回格式）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfMenuButton {
    /// 菜单的类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// 菜单名称
    pub name: String,
    /// 对于不同的菜单类型，value 的值意义不同
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// 网页链接
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 菜单 KEY 值
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// 图文消息的信息
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub news_info: Option<NewsInfo>,
    /// 二级菜单
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_button: Option<SelfMenuSubButtonList>,
}

/// 二级菜单列表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfMenuSubButtonList {
    pub list: Vec<SelfMenuButton>,
}

/// 图文消息信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsInfo {
    /// 图文消息列表
    pub list: Vec<NewsItem>,
}

/// 图文消息列表项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsItem {
    /// 标题
    pub title: String,
    /// 摘要
    #[serde(default)]
    pub digest: Option<String>,
    /// 作者
    #[serde(default)]
    pub author: Option<String>,
    /// 是否显示封面，0 为不显示，1 为显示
    #[serde(default)]
    pub show_cover: Option<i32>,
    /// 封面图片的 URL
    #[serde(default)]
    pub cover_url: Option<String>,
    /// 正文的 URL
    #[serde(default)]
    pub content_url: Option<String>,
    /// 原文的 URL
    #[serde(default)]
    pub source_url: Option<String>,
}

// ========================================
// 测试个性化菜单匹配结果
// ========================================

/// 测试个性化菜单匹配结果响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TryMatchResponse {
    pub button: Vec<MenuButton>,
}

// ========================================
// 删除个性化菜单请求
// ========================================

/// 删除个性化菜单请求体
#[derive(Debug, Clone, Serialize)]
struct DelConditionalBody {
    menuid: String,
}

// ========================================
// CustomMenu 客户端
// ========================================

/// 自定义菜单客户端
pub struct CustomMenu {
    pub client: WechatMp,
}

impl CustomMenu {
    pub fn new(client: WechatMp) -> Self {
        CustomMenu { client }
    }

    // ========================================
    // 默认菜单
    // ========================================

    /// 创建自定义菜单
    pub async fn create(&self, button: Vec<MenuButton>) -> Result<()> {
        debug!("create custom menu button count: {}", button.len());

        if button.is_empty() || button.len() > 3 {
            return Err(Error::InvalidParameter(
                "一级菜单数量必须在 1-3 之间".to_string(),
            ));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(MenuCreateBody { button })?;

        let request = RequestBuilder::new(constants::MP_MENU_CREATE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 删除当前使用的自定义菜单（包括默认菜单及全部个性化菜单）
    pub async fn delete(&self) -> Result<()> {
        debug!("delete custom menu");

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let request = RequestBuilder::new(constants::MP_MENU_DELETE_END_POINT)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 获取自定义菜单配置（返回 API 创建的菜单结构）
    pub async fn get(&self) -> Result<MenuGetResponse> {
        debug!("get custom menu");

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let request = RequestBuilder::new(constants::MP_MENU_GET_END_POINT)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<MenuGetResponse>()
    }

    /// 查询自定义菜单信息（返回官网或 API 设置的当前菜单配置）
    pub async fn get_current_selfmenu_info(&self) -> Result<SelfMenuInfoResponse> {
        debug!("get current selfmenu info");

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let request = RequestBuilder::new(constants::MP_MENU_GET_CURRENT_SELFMENU_INFO_END_POINT)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<SelfMenuInfoResponse>()
    }

    // ========================================
    // 个性化菜单
    // ========================================

    /// 创建个性化菜单
    pub async fn add_conditional(
        &self,
        button: Vec<MenuButton>,
        matchrule: MatchRule,
    ) -> Result<ConditionalMenuResponse> {
        debug!("add conditional menu");

        if button.is_empty() || button.len() > 3 {
            return Err(Error::InvalidParameter(
                "一级菜单数量必须在 1-3 之间".to_string(),
            ));
        }
        matchrule.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(ConditionalMenuBody { button, matchrule })?;

        let request = RequestBuilder::new(constants::MP_MENU_ADD_CONDITIONAL_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<ConditionalMenuResponse>()
    }

    /// 删除个性化菜单
    pub async fn del_conditional(&self, menuid: &str) -> Result<()> {
        debug!("delete conditional menu menuid: {}", menuid);

        if menuid.is_empty() {
            return Err(Error::InvalidParameter("menuid 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(DelConditionalBody {
            menuid: menuid.to_string(),
        })?;

        let request = RequestBuilder::new(constants::MP_MENU_DEL_CONDITIONAL_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 测试个性化菜单匹配结果
    pub async fn try_match(&self, user_id: &str) -> Result<TryMatchResponse> {
        debug!("try match menu user_id: {}", user_id);

        if user_id.is_empty() {
            return Err(Error::InvalidParameter("user_id 不能为空".to_string()));
        }

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "user_id": user_id,
        });

        let request = RequestBuilder::new(constants::MP_MENU_TRY_MATCH_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<TryMatchResponse>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_menu_button_click() {
        let btn = MenuButton::click("今日歌曲", "V1001_TODAY_MUSIC");
        assert_eq!(btn.r#type.as_deref(), Some("click"));
        assert_eq!(btn.name, "今日歌曲");
        assert_eq!(btn.key.as_deref(), Some("V1001_TODAY_MUSIC"));
        assert!(btn.sub_button.is_none());
    }

    #[test]
    fn test_menu_button_view() {
        let btn = MenuButton::view("搜索", "https://www.soso.com/");
        assert_eq!(btn.r#type.as_deref(), Some("view"));
        assert_eq!(btn.name, "搜索");
        assert_eq!(btn.url.as_deref(), Some("https://www.soso.com/"));
    }

    #[test]
    fn test_menu_button_sub_menu() {
        let sub = vec![MenuButton::click("子菜单1", "k1")];
        let btn = MenuButton::sub_menu("菜单", sub);
        assert!(btn.r#type.is_none());
        assert_eq!(btn.name, "菜单");
        assert!(btn.sub_button.is_some());
        assert_eq!(btn.sub_button.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_menu_button_miniprogram() {
        let btn = MenuButton::miniprogram(
            "小程序",
            "https://example.com/",
            "wx_appid",
            "pages/index/index",
        );
        assert_eq!(btn.r#type.as_deref(), Some("miniprogram"));
        assert_eq!(btn.appid.as_deref(), Some("wx_appid"));
        assert_eq!(btn.pagepath.as_deref(), Some("pages/index/index"));
    }

    #[test]
    fn test_match_rule_validate() {
        let rule = MatchRule::new();
        assert!(rule.validate().is_err());

        let rule = MatchRule::new().with_tag_id("1");
        assert!(rule.validate().is_ok());

        let rule = MatchRule::new().with_client_platform("1");
        assert!(rule.validate().is_ok());
    }

    #[test]
    fn test_conditional_menu_response() {
        let json = r#"{"menuid":"208379533","errcode":0,"errmsg":"ok"}"#;
        let resp: ConditionalMenuResponse = serde_json::from_str(json).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.menuid.as_deref(), Some("208379533"));
    }

    #[test]
    fn test_menu_get_response() {
        let json = r#"{
            "menu": {
                "button": [
                    {"type":"click","name":"今日歌曲","key":"V1001_TODAY_MUSIC"},
                    {"name":"菜单","sub_button":[{"type":"view","name":"搜索","url":"http://www.soso.com/"}]}
                ]
            },
            "conditionalmenu": [
                {
                    "button": [{"type":"click","name":"个性化","key":"V1"}],
                    "matchrule":{"tag_id":"100"},
                    "menuid":"208379533"
                }
            ]
        }"#;
        let resp: MenuGetResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.menu.button.len(), 2);
        assert!(resp.conditionalmenu.is_some());
        assert_eq!(resp.conditionalmenu.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_self_menu_info_response() {
        let json = r#"{
            "is_menu_open": 1,
            "selfmenu_info": {
                "button": [
                    {
                        "type": "click",
                        "name": "今日歌曲",
                        "key": "V1001_TODAY_MUSIC"
                    },
                    {
                        "name": "菜单",
                        "sub_button": {
                            "list": [
                                {
                                    "type": "view",
                                    "name": "搜索",
                                    "url": "http://www.soso.com/"
                                }
                            ]
                        }
                    }
                ]
            }
        }"#;
        let resp: SelfMenuInfoResponse = serde_json::from_str(json).unwrap();
        assert!(resp.is_menu_open());
        assert_eq!(resp.selfmenu_info.button.len(), 2);
    }

    #[test]
    fn test_try_match_response() {
        let json = r#"{
            "button": [
                {"type":"click","name":"今日歌曲","key":"V1001_TODAY_MUSIC"}
            ]
        }"#;
        let resp: TryMatchResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.button.len(), 1);
    }

    #[test]
    fn test_news_info_deserialize() {
        let json = r#"{
            "list": [
                {
                    "title": "标题",
                    "digest": "摘要",
                    "author": "作者",
                    "show_cover": 1,
                    "cover_url": "http://img.com/1.jpg",
                    "content_url": "http://content.com/1",
                    "source_url": "http://source.com/1"
                }
            ]
        }"#;
        let news: NewsInfo = serde_json::from_str(json).unwrap();
        assert_eq!(news.list.len(), 1);
        assert_eq!(news.list[0].title, "标题");
        assert_eq!(news.list[0].show_cover, Some(1));
    }
}
