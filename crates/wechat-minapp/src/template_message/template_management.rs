use super::{MessageResponse, TemplateMessage};
use crate::constants;
use http::Method;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 模板类目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
}

/// 获取类目响应 (getCategory)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCategoryResponse {
    #[serde(default)]
    pub data: Vec<Category>,
}

/// 获取类目下的公共模板的参数 (getPubNewTemplatetitles)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPubTemplateTitlesArgs {
    ids: String,
    start: u32,
    limit: u32,
}

/// 获取类目下的公共模板参数构建器
#[derive(Debug, Default)]
pub struct GetPubTemplateTitlesArgsBuilder {
    ids: Option<String>,
    start: Option<u32>,
    limit: Option<u32>,
}

impl GetPubTemplateTitlesArgs {
    pub fn builder() -> GetPubTemplateTitlesArgsBuilder {
        GetPubTemplateTitlesArgsBuilder::new()
    }

    pub fn ids(&self) -> &str {
        &self.ids
    }

    pub fn start(&self) -> u32 {
        self.start
    }

    pub fn limit(&self) -> u32 {
        self.limit
    }
}

impl GetPubTemplateTitlesArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 类目 id，多个用逗号隔开
    pub fn ids(mut self, ids: impl Into<String>) -> Self {
        self.ids = Some(ids.into());
        self
    }

    /// 分页起始位置，从 0 开始计数
    pub fn start(mut self, start: u32) -> Self {
        self.start = Some(start);
        self
    }

    /// 拉取条数，最大 30
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn build(self) -> Result<GetPubTemplateTitlesArgs> {
        let ids = self
            .ids
            .ok_or_else(|| Error::InvalidParameter("ids 不能为空".to_string()))?;
        let normalized_ids = ids
            .split(',')
            .map(|part| part.trim())
            .map(|part| {
                if part.is_empty() || part.parse::<u64>().is_err() {
                    Err(Error::InvalidParameter(
                        "ids 必须是逗号分隔的类目 id".to_string(),
                    ))
                } else {
                    Ok(part.to_string())
                }
            })
            .collect::<Result<Vec<_>>>()?
            .join(",");
        if normalized_ids.is_empty() {
            return Err(Error::InvalidParameter(
                "ids 必须是逗号分隔的类目 id".to_string(),
            ));
        }

        let start = self
            .start
            .ok_or_else(|| Error::InvalidParameter("start 不能为空".to_string()))?;
        let limit = self
            .limit
            .ok_or_else(|| Error::InvalidParameter("limit 不能为空".to_string()))?;
        if !(1..=30).contains(&limit) {
            return Err(Error::InvalidParameter("limit 范围应为 1-30".to_string()));
        }

        Ok(GetPubTemplateTitlesArgs {
            ids: normalized_ids,
            start,
            limit,
        })
    }
}

/// 公共模板标题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PubTemplateTitle {
    #[serde(default)]
    pub tid: i64,
    #[serde(default)]
    pub title: String,
    #[serde(rename = "type", default)]
    pub type_: i64,
    #[serde(rename = "categoryId", default)]
    pub category_id: i64,
}

/// 获取类目下的公共模板响应 (getPubNewTemplatetitles)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPubTemplateTitlesResponse {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub data: Vec<PubTemplateTitle>,
}

/// 模板关键词
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateKeyword {
    #[serde(default)]
    pub kid: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub example: String,
    #[serde(default)]
    pub rule: String,
}

/// 获取模板中的关键词响应 (getpubnewtemplatekeywords)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPubTemplateKeywordsResponse {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub data: Vec<TemplateKeyword>,
}

/// 选用模板的参数 (addwxanewtemplate)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddTemplateArgs {
    tid: String,
    #[serde(rename = "kidList")]
    kid_list: Vec<i64>,
    #[serde(rename = "sceneDesc")]
    scene_desc: String,
}

/// 选用模板参数构建器
#[derive(Debug, Default)]
pub struct AddTemplateArgsBuilder {
    tid: Option<String>,
    kid_list: Vec<i64>,
    scene_desc: Option<String>,
}

impl AddTemplateArgs {
    pub fn builder() -> AddTemplateArgsBuilder {
        AddTemplateArgsBuilder::new()
    }

    pub fn tid(&self) -> &str {
        &self.tid
    }

    pub fn kid_list(&self) -> &[i64] {
        &self.kid_list
    }

    pub fn scene_desc(&self) -> &str {
        &self.scene_desc
    }
}

impl AddTemplateArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 模板标题 id
    pub fn tid(mut self, tid: impl Into<String>) -> Self {
        self.tid = Some(tid.into());
        self
    }

    /// 开发者自行组合好的模板关键词列表
    pub fn kid_list(mut self, kid_list: impl IntoIterator<Item = i64>) -> Self {
        self.kid_list = kid_list.into_iter().collect();
        self
    }

    /// 追加一个模板关键词 id
    pub fn kid(mut self, kid: i64) -> Self {
        self.kid_list.push(kid);
        self
    }

    /// 服务场景描述，15 个字以内
    pub fn scene_desc(mut self, scene_desc: impl Into<String>) -> Self {
        self.scene_desc = Some(scene_desc.into());
        self
    }

    pub fn build(self) -> Result<AddTemplateArgs> {
        let tid = self
            .tid
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("tid 不能为空".to_string()))?;

        // 新版一次性订阅消息模板（tid >= 10000001 且 < 20000000）kidList 传空数组；
        // 其余模板支持 2-5 个关键词组合。
        if !self.kid_list.is_empty() && !(2..=5).contains(&self.kid_list.len()) {
            return Err(Error::InvalidParameter(
                "kidList 关键词数量应为 2-5 个（新版一次性订阅模板可为空数组）".to_string(),
            ));
        }

        let scene_desc = self
            .scene_desc
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("sceneDesc 不能为空".to_string()))?;
        if scene_desc.chars().count() > 15 {
            return Err(Error::InvalidParameter(
                "sceneDesc 不能超过 15 个字".to_string(),
            ));
        }

        Ok(AddTemplateArgs {
            tid,
            kid_list: self.kid_list,
            scene_desc,
        })
    }
}

/// 选用模板响应 (addwxanewtemplate)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddTemplateResponse {
    #[serde(rename = "priTmplId", default)]
    pub pri_tmpl_id: String,
}

impl AddTemplateResponse {
    pub fn pri_tmpl_id(&self) -> &str {
        &self.pri_tmpl_id
    }
}

/// 模板关键词枚举值范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordEnumValue {
    #[serde(rename = "keywordCode", default)]
    pub keyword_code: String,
    #[serde(rename = "enumValueList", default)]
    pub enum_value_list: Vec<String>,
}

/// 已有模板条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateItem {
    #[serde(rename = "priTmplId", default)]
    pub pri_tmpl_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub example: String,
    #[serde(rename = "type", default)]
    pub type_: i64,
    #[serde(rename = "keywordEnumValueList", default)]
    pub keyword_enum_value_list: Vec<KeywordEnumValue>,
}

/// 获取已有模板列表响应 (getwxapubnewtemplate)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTemplatesResponse {
    #[serde(default)]
    pub data: Vec<TemplateItem>,
}

impl TemplateMessage {
    /// 获取类目 (getCategory)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_getcategory.html)
    pub async fn get_category(&self) -> Result<GetCategoryResponse> {
        debug!("get category");
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let request = RequestBuilder::new(constants::USER_NEW_TMPL_GET_CATEGORY_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("get category response: {:#?}", response);
        response.to_json()
    }

    /// 获取类目下的公共模板 (getPubNewTemplatetitles)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_getpubnewtemplatetitles.html)
    pub async fn get_pub_template_titles(
        &self,
        args: GetPubTemplateTitlesArgs,
    ) -> Result<GetPubTemplateTitlesResponse> {
        debug!("get pub template titles args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "ids": args.ids,
            "start": args.start,
            "limit": args.limit,
        });
        let request =
            RequestBuilder::new(constants::USER_NEW_TMPL_GET_PUB_TEMPLATE_TITLES_END_POINT)
                .method(Method::GET)
                .query(query)
                .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("get pub template titles response: {:#?}", response);
        response.to_json()
    }

    /// 获取模板中的关键词 (getpubnewtemplatekeywords)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_getpubnewtemplatekeywords.html)
    pub async fn get_pub_template_keywords(
        &self,
        tid: &str,
    ) -> Result<GetPubTemplateKeywordsResponse> {
        if tid.trim().is_empty() {
            return Err(Error::InvalidParameter("tid 不能为空".to_string()));
        }
        debug!("get pub template keywords tid: {}", tid);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
            "tid": tid,
        });
        let request =
            RequestBuilder::new(constants::USER_NEW_TMPL_GET_PUB_TEMPLATE_KEYWORDS_END_POINT)
                .method(Method::GET)
                .query(query)
                .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("get pub template keywords response: {:#?}", response);
        response.to_json()
    }

    /// 选用模板 (addwxanewtemplate)
    ///
    /// 从公共模板库中选用模板到私有模板库。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_addwxanewtemplate.html)
    pub async fn add_template(&self, args: AddTemplateArgs) -> Result<AddTemplateResponse> {
        debug!("add template args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::USER_NEW_TMPL_ADD_TEMPLATE_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("add template response: {:#?}", response);
        response.to_json()
    }

    /// 获取已有模板列表 (getwxapubnewtemplate)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_getwxapubnewtemplate.html)
    pub async fn get_templates(&self) -> Result<GetTemplatesResponse> {
        debug!("get templates");
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let request = RequestBuilder::new(constants::USER_NEW_TMPL_GET_TEMPLATE_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("get templates response: {:#?}", response);
        response.to_json()
    }

    /// 删除模板 (delwxanewtemplate)
    ///
    /// 删除私有模板库中的模板。
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_delwxanewtemplate.html)
    pub async fn delete_template(&self, pri_tmpl_id: &str) -> Result<MessageResponse> {
        if pri_tmpl_id.trim().is_empty() {
            return Err(Error::InvalidParameter("priTmplId 不能为空".to_string()));
        }
        debug!("delete template priTmplId: {}", pri_tmpl_id);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::json!({
            "priTmplId": pri_tmpl_id,
        });
        let request = RequestBuilder::new(constants::USER_NEW_TMPL_DEL_TEMPLATE_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("delete template response: {:#?}", response);
        response.to_json()
    }
}
