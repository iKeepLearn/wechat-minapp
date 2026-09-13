//! 微信服务号用户管理模块
//!
//! 提供用户管理相关 API，包括标签管理、用户信息、黑名单等功能
//! [官方文档 - 用户管理](https://developers.weixin.qq.com/doc/service/api/usermanage)
//!
//! # 功能
//!
//! - 标签管理（创建、删除、编辑、查询）
//! - 用户标签管理（批量打标、取消打标、查询用户标签）
//! - 用户信息（获取用户基本信息、批量获取、关注用户列表）
//! - 备注名设置
//! - 黑名单管理（拉黑、取消拉黑、获取黑名单）
//! - openid 转换

pub mod tag;
pub mod user_info;

use crate::WechatMp;

pub use tag::{
    Tag, TagCreateArgs, TagFansArgs, TagFansResponse, TagListResponse, TagUpdateArgs,
    UserTagListResponse,
};
pub use user_info::{
    BatchUserInfoArgs, BatchUserInfoResponse, BlacklistResponse, ChangeOpenIdArgs,
    ChangeOpenIdResult, GetFollowersResponse, UserInfoArgs, UserInfoItem, UserInfoResponse,
    UserRemarkArgs,
};

/// 用户管理客户端
pub struct User {
    pub client: WechatMp,
}

impl User {
    pub fn new(client: WechatMp) -> Self {
        User { client }
    }
}
