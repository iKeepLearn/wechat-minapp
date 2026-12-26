//! 微信小程序模板消息模块
//!
//! ## 功能
//! - [`send_message`] 发送模板消息
//! - [`template_management`] 订阅消息模板管理
//! - [`updatable_message`] 动态消息（activity_id、修改动态消息、聊天工具动态卡片消息）
//! - [`service_card`] 服务卡片（激活/更新/扩展信息/查询状态）
//!
pub mod send_message;
pub mod service_card;
pub mod template_management;
pub mod updatable_message;

use crate::WechatMinapp;
pub use send_message::{SendMessageArgs, SendMessageResponse};
use serde::{Deserialize, Serialize};
pub use service_card::{
    GetUserNotifyArgs, GetUserNotifyResponse, SetUserNotifyArgs, SetUserNotifyExtArgs,
    UserNotifyInfo,
};
pub use template_management::{
    AddTemplateArgs, AddTemplateResponse, Category, GetCategoryResponse,
    GetPubTemplateKeywordsResponse, GetPubTemplateTitlesArgs, GetPubTemplateTitlesResponse,
    GetTemplatesResponse, KeywordEnumValue, PubTemplateTitle, TemplateItem, TemplateKeyword,
};
pub use updatable_message::{
    ChatToolVersionType, CreateActivityIdArgs, CreateActivityIdResponse, ParticipatorInfo,
    ParticipatorState, SetChatToolMsgArgs, SetUpdatableMsgArgs, TargetState, UpdatableMsgParameter,
    UpdatableMsgTemplateInfo,
};

/// 通用消息接口响应
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessageResponse {
    #[serde(default)]
    pub errcode: i32,
    #[serde(default)]
    pub errmsg: String,
}

impl MessageResponse {
    /// 检查请求是否成功（errcode 为 0）
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

pub struct TemplateMessage {
    pub client: WechatMinapp,
}

impl TemplateMessage {
    pub fn new(client: WechatMinapp) -> Self {
        TemplateMessage { client }
    }
}
