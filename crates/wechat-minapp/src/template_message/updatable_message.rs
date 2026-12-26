use super::{MessageResponse, TemplateMessage};
use crate::constants;
use http::Method;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 动态消息修改后的状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum TargetState {
    /// 未开始
    NotStarted = 0,
    /// 已开始
    Started = 1,
}

/// 聊天工具动态卡片消息版本类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum ChatToolVersionType {
    /// 正式版
    Formal = 0,
    /// 开发版
    Develop = 1,
    /// 体验版
    Trial = 2,
}

/// 聊天室成员对卡片事件的完成状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum ParticipatorState {
    /// 未完成
    Pending = 0,
    /// 已完成
    Completed = 1,
}

/// 动态消息模板参数
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdatableMsgParameter {
    pub name: String,
    pub value: String,
}

impl UpdatableMsgParameter {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Result<Self> {
        let name = name.into();
        let value = value.into();
        if name.trim().is_empty() {
            return Err(Error::InvalidParameter("参数 name 不能为空".to_string()));
        }
        if value.trim().is_empty() {
            return Err(Error::InvalidParameter("参数 value 不能为空".to_string()));
        }
        Ok(Self { name, value })
    }
}

/// 动态消息对应的模板信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatableMsgTemplateInfo {
    pub parameter_list: Vec<UpdatableMsgParameter>,
}

impl UpdatableMsgTemplateInfo {
    pub fn builder() -> UpdatableMsgTemplateInfoBuilder {
        UpdatableMsgTemplateInfoBuilder::new()
    }
}

/// 动态消息模板信息构建器
#[derive(Debug, Default)]
pub struct UpdatableMsgTemplateInfoBuilder {
    parameters: Vec<(String, String)>,
    parameter_list: Option<Vec<UpdatableMsgParameter>>,
}

impl UpdatableMsgTemplateInfoBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn parameter(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.parameters.push((name.into(), value.into()));
        self
    }

    pub fn parameter_list(mut self, parameter_list: Vec<UpdatableMsgParameter>) -> Self {
        self.parameter_list = Some(parameter_list);
        self
    }

    pub fn build(self) -> Result<UpdatableMsgTemplateInfo> {
        let parameter_list = if let Some(parameter_list) = self.parameter_list {
            if !self.parameters.is_empty() {
                return Err(Error::InvalidParameter(
                    "parameter_list 与 parameter 不能同时设置".to_string(),
                ));
            }
            parameter_list
        } else {
            self.parameters
                .into_iter()
                .map(|(name, value)| UpdatableMsgParameter::new(name, value))
                .collect::<Result<Vec<_>>>()?
        };

        if parameter_list.is_empty() {
            return Err(Error::InvalidParameter(
                "parameter_list 不能为空".to_string(),
            ));
        }

        Ok(UpdatableMsgTemplateInfo { parameter_list })
    }
}

/// 创建 activity_id 的参数 (createActivityId)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateActivityIdArgs {
    #[serde(skip)]
    unionid: Option<String>,
    #[serde(skip)]
    openid: Option<String>,
}

/// 创建 activity_id 参数构建器
#[derive(Debug, Default)]
pub struct CreateActivityIdArgsBuilder {
    unionid: Option<String>,
    openid: Option<String>,
}

impl CreateActivityIdArgs {
    pub fn builder() -> CreateActivityIdArgsBuilder {
        CreateActivityIdArgsBuilder::new()
    }

    pub fn unionid(&self) -> Option<&str> {
        self.unionid.as_deref()
    }

    pub fn openid(&self) -> Option<&str> {
        self.openid.as_deref()
    }
}

impl CreateActivityIdArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 为私密消息创建 activity_id 时，指定分享者为 unionid 用户
    pub fn unionid(mut self, unionid: impl Into<String>) -> Self {
        self.unionid = Some(unionid.into());
        self
    }

    /// 为私密消息创建 activity_id 时，指定分享者为 openid 用户
    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    pub fn build(self) -> Result<CreateActivityIdArgs> {
        if let Some(value) = &self.unionid
            && value.trim().is_empty()
        {
            return Err(Error::InvalidParameter(
                "unionid 不能为空字符串".to_string(),
            ));
        }
        if let Some(value) = &self.openid
            && value.trim().is_empty()
        {
            return Err(Error::InvalidParameter("openid 不能为空字符串".to_string()));
        }
        if self.unionid.is_some() && self.openid.is_some() {
            return Err(Error::InvalidParameter(
                "openid 与 unionid 只能设置一个".to_string(),
            ));
        }
        Ok(CreateActivityIdArgs {
            unionid: self.unionid,
            openid: self.openid,
        })
    }
}

/// 创建 activity_id 的响应 (createActivityId)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateActivityIdResponse {
    #[serde(default)]
    pub activity_id: String,
    #[serde(default)]
    pub expiration_time: u64,
}

/// 修改动态消息的参数 (setUpdatableMsg)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetUpdatableMsgArgs {
    activity_id: String,
    target_state: TargetState,
    template_info: UpdatableMsgTemplateInfo,
}

/// 修改动态消息参数构建器
#[derive(Debug, Default)]
pub struct SetUpdatableMsgArgsBuilder {
    activity_id: Option<String>,
    target_state: Option<TargetState>,
    template_info: Option<UpdatableMsgTemplateInfo>,
    parameters: Vec<(String, String)>,
}

impl SetUpdatableMsgArgs {
    pub fn builder() -> SetUpdatableMsgArgsBuilder {
        SetUpdatableMsgArgsBuilder::new()
    }

    pub fn activity_id(&self) -> &str {
        &self.activity_id
    }

    pub fn target_state(&self) -> TargetState {
        self.target_state
    }

    pub fn template_info(&self) -> &UpdatableMsgTemplateInfo {
        &self.template_info
    }
}

impl SetUpdatableMsgArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn activity_id(mut self, activity_id: impl Into<String>) -> Self {
        self.activity_id = Some(activity_id.into());
        self
    }

    pub fn target_state(mut self, target_state: TargetState) -> Self {
        self.target_state = Some(target_state);
        self
    }

    pub fn template_info(mut self, template_info: UpdatableMsgTemplateInfo) -> Self {
        self.template_info = Some(template_info);
        self
    }

    /// 追加一个需要修改的模板参数
    pub fn parameter(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.parameters.push((name.into(), value.into()));
        self
    }

    pub fn build(self) -> Result<SetUpdatableMsgArgs> {
        let activity_id = self
            .activity_id
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("activity_id 不能为空".to_string()))?;
        let target_state = self
            .target_state
            .ok_or_else(|| Error::InvalidParameter("target_state 不能为空".to_string()))?;

        let template_info = if let Some(template_info) = self.template_info {
            if !self.parameters.is_empty() {
                return Err(Error::InvalidParameter(
                    "template_info 与 parameter 不能同时设置".to_string(),
                ));
            }
            template_info
        } else {
            UpdatableMsgTemplateInfo::builder()
                .parameter_list(
                    self.parameters
                        .into_iter()
                        .map(|(name, value)| UpdatableMsgParameter::new(name, value))
                        .collect::<Result<Vec<_>>>()?,
                )
                .build()?
        };

        Ok(SetUpdatableMsgArgs {
            activity_id,
            target_state,
            template_info,
        })
    }
}

/// 聊天室成员状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticipatorInfo {
    group_openid: String,
    state: ParticipatorState,
}

impl ParticipatorInfo {
    pub fn new(group_openid: impl Into<String>, state: ParticipatorState) -> Result<Self> {
        let group_openid = group_openid.into();
        if group_openid.trim().is_empty() {
            return Err(Error::InvalidParameter("group_openid 不能为空".to_string()));
        }
        Ok(Self {
            group_openid,
            state,
        })
    }

    pub fn group_openid(&self) -> &str {
        &self.group_openid
    }

    pub fn state(&self) -> ParticipatorState {
        self.state
    }
}

/// 修改小程序聊天工具的动态卡片消息的参数 (setChatToolMsg)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetChatToolMsgArgs {
    activity_id: String,
    target_state: TargetState,
    template_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    participator_info_list: Option<Vec<ParticipatorInfo>>,
    version_type: ChatToolVersionType,
}

/// 修改小程序聊天工具的动态卡片消息参数构建器
#[derive(Debug, Default)]
pub struct SetChatToolMsgArgsBuilder {
    activity_id: Option<String>,
    target_state: Option<TargetState>,
    template_id: Option<String>,
    participator_info_list: Vec<ParticipatorInfo>,
    version_type: Option<ChatToolVersionType>,
}

impl SetChatToolMsgArgs {
    pub fn builder() -> SetChatToolMsgArgsBuilder {
        SetChatToolMsgArgsBuilder::new()
    }

    pub fn activity_id(&self) -> &str {
        &self.activity_id
    }

    pub fn target_state(&self) -> TargetState {
        self.target_state
    }

    pub fn template_id(&self) -> &str {
        &self.template_id
    }

    pub fn participator_info_list(&self) -> Option<&[ParticipatorInfo]> {
        self.participator_info_list.as_deref()
    }

    pub fn version_type(&self) -> ChatToolVersionType {
        self.version_type
    }
}

impl SetChatToolMsgArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn activity_id(mut self, activity_id: impl Into<String>) -> Self {
        self.activity_id = Some(activity_id.into());
        self
    }

    pub fn target_state(mut self, target_state: TargetState) -> Self {
        self.target_state = Some(target_state);
        self
    }

    pub fn template_id(mut self, template_id: impl Into<String>) -> Self {
        self.template_id = Some(template_id.into());
        self
    }

    pub fn participator_info(mut self, info: ParticipatorInfo) -> Self {
        self.participator_info_list.push(info);
        self
    }

    pub fn participator_info_list(mut self, list: Vec<ParticipatorInfo>) -> Self {
        self.participator_info_list = list;
        self
    }

    pub fn version_type(mut self, version_type: ChatToolVersionType) -> Self {
        self.version_type = Some(version_type);
        self
    }

    pub fn build(self) -> Result<SetChatToolMsgArgs> {
        let activity_id = self
            .activity_id
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("activity_id 不能为空".to_string()))?;
        let target_state = self
            .target_state
            .ok_or_else(|| Error::InvalidParameter("target_state 不能为空".to_string()))?;
        let template_id = self
            .template_id
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Error::InvalidParameter("template_id 不能为空".to_string()))?;
        let version_type = self
            .version_type
            .ok_or_else(|| Error::InvalidParameter("version_type 不能为空".to_string()))?;

        let participator_info_list = if self.participator_info_list.is_empty() {
            None
        } else {
            Some(self.participator_info_list)
        };

        Ok(SetChatToolMsgArgs {
            activity_id,
            target_state,
            template_id,
            participator_info_list,
            version_type,
        })
    }
}

impl TemplateMessage {
    /// 创建 activity_id (createActivityId)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/updatable-message/api_createactivityid.html)
    pub async fn create_activity_id(
        &self,
        args: CreateActivityIdArgs,
    ) -> Result<CreateActivityIdResponse> {
        debug!("create activity id args: {:?}", args);
        let mut query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        if let Some(unionid) = args.unionid {
            query["unionid"] = serde_json::Value::String(unionid);
        }
        if let Some(openid) = args.openid {
            query["openid"] = serde_json::Value::String(openid);
        }
        let request = RequestBuilder::new(constants::CREATE_ACTIVITY_ID_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("create activity id response: {:#?}", response);
        response.to_json()
    }

    /// 修改动态消息 (setUpdatableMsg)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/updatable-message/api_setupdatablemsg.html)
    pub async fn set_updatable_msg(&self, args: SetUpdatableMsgArgs) -> Result<MessageResponse> {
        debug!("set updatable msg args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::SET_UPDATABLE_MSG_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("set updatable msg response: {:#?}", response);
        response.to_json()
    }

    /// 修改小程序聊天工具的动态卡片消息 (setChatToolMsg)
    ///
    /// [官方文档](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/updatable-message/api_setchattoolmsg.html)
    pub async fn set_chat_tool_msg(&self, args: SetChatToolMsgArgs) -> Result<MessageResponse> {
        debug!("set chat tool msg args: {:?}", args);
        let query = serde_json::json!({
            "access_token": self.client.token().await?,
        });
        let body = serde_json::to_value(args)?;
        let request = RequestBuilder::new(constants::SET_CHAT_TOOL_MSG_END_POINT)
            .query(query)
            .body(body)
            .build()?;
        let response = self.client.core.client.execute(request).await?;
        debug!("set chat tool msg response: {:#?}", response);
        response.to_json()
    }
}
