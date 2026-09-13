//! 用户信息模块
//!
//! 提供微信服务号用户信息相关 API
//! [官方文档 - 用户信息](https://developers.weixin.qq.com/doc/service/api/usermanage/userinfo)

use super::User;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};
use http::Method;

/// 获取用户信息请求参数
#[derive(Debug, Clone)]
pub struct UserInfoArgs {
    /// 用户的标识
    pub openid: String,
    /// 返回国家地区语言版本，zh_CN 简体，zh_TW 繁体，en 英语
    pub lang: Option<String>,
}

impl UserInfoArgs {
    pub fn new(openid: impl Into<String>) -> Self {
        Self {
            openid: openid.into(),
            lang: None,
        }
    }

    pub fn with_lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(lang.into());
        self
    }
}

/// 用户基本信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfoResponse {
    /// 用户是否订阅该公众号标识，值为0时，代表此用户没有关注该公众号，拉取不到其余信息
    pub subscribe: i32,
    /// 用户的标识，对当前公众号唯一
    pub openid: String,
    /// 用户的语言，简体中文为zh_CN（已不再返回）
    #[serde(default)]
    pub language: Option<String>,
    /// 用户关注时间，为时间戳
    pub subscribe_time: i64,
    /// 只有在将公众号绑定到微信开放平台账号后，才会出现该字段
    #[serde(default)]
    pub unionid: Option<String>,
    /// 公众号运营者对粉丝的备注
    #[serde(default)]
    pub remark: Option<String>,
    /// 用户所在的分组ID（兼容旧的用户分组接口）
    #[serde(default)]
    pub groupid: Option<i32>,
    /// 用户被打上的标签ID列表
    #[serde(default)]
    pub tagid_list: Vec<i32>,
    /// 用户关注的渠道来源
    #[serde(default)]
    pub subscribe_scene: Option<String>,
    /// 二维码扫码场景（开发者自定义）
    #[serde(default)]
    pub qr_scene: Option<i64>,
    /// 二维码扫码场景描述（开发者自定义）
    #[serde(default)]
    pub qr_scene_str: Option<String>,
}

impl UserInfoResponse {
    /// 检查用户是否已关注
    pub fn is_subscribed(&self) -> bool {
        self.subscribe == 1
    }
}

/// 批量获取用户信息 - 单个用户请求项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfoItem {
    /// 用户的标识
    pub openid: String,
    /// 国家地区语言版本，zh_CN 简体，zh_TW 繁体，en 英语
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 批量获取用户信息请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
struct BatchUserInfoBody {
    user_list: Vec<UserInfoItem>,
}

/// 批量获取用户信息请求参数
#[derive(Debug, Clone)]
pub struct BatchUserInfoArgs {
    /// 用户列表，最多支持一次拉取100条
    pub user_list: Vec<UserInfoItem>,
}

impl BatchUserInfoArgs {
    pub fn new(user_list: Vec<UserInfoItem>) -> Self {
        Self { user_list }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.user_list.is_empty() {
            return Err(Error::InvalidParameter(
                "user_list 不能为空".to_string(),
            ));
        }
        if self.user_list.len() > 100 {
            return Err(Error::InvalidParameter(
                "user_list 最多100条".to_string(),
            ));
        }
        Ok(())
    }
}

/// 批量获取用户信息响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchUserInfoResponse {
    pub user_info_list: Vec<UserInfoResponse>,
}

/// 获取关注用户列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFollowersResponse {
    /// 关注该公众账号的总用户数
    pub total: i32,
    /// 拉取的 OPENID 个数，最大值为10000
    pub count: i32,
    /// 列表数据，OPENID的列表
    #[serde(default)]
    pub data: Option<FollowersData>,
    /// 拉取列表的最后一个用户的OPENID
    pub next_openid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FollowersData {
    pub openid: Vec<String>,
}

/// 设置用户备注名请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRemarkArgs {
    /// 用户标识
    pub openid: String,
    /// 新的备注名，长度必须小于30字节
    pub remark: String,
}

impl UserRemarkArgs {
    pub fn new(openid: impl Into<String>, remark: impl Into<String>) -> Self {
        Self {
            openid: openid.into(),
            remark: remark.into(),
        }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.openid.is_empty() {
            return Err(Error::InvalidParameter("openid 不能为空".to_string()));
        }
        if self.remark.is_empty() {
            return Err(Error::InvalidParameter("remark 不能为空".to_string()));
        }
        if self.remark.len() > 30 {
            return Err(Error::InvalidParameter(
                "remark 长度不能超过30字节".to_string(),
            ));
        }
        Ok(())
    }
}

/// 黑名单管理 - openid 列表请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenidListArgs {
    /// 需要拉入/移出黑名单的用户 openid 列表
    pub openid_list: Vec<String>,
}

impl OpenidListArgs {
    pub fn new(openid_list: Vec<String>) -> Self {
        Self { openid_list }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.openid_list.is_empty() {
            return Err(Error::InvalidParameter(
                "openid_list 不能为空".to_string(),
            ));
        }
        if self.openid_list.len() > 20 {
            return Err(Error::InvalidParameter(
                "openid_list 最多20个".to_string(),
            ));
        }
        Ok(())
    }
}

/// 获取黑名单请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetBlacklistArgs {
    /// 当 begin_openid 为空时，默认从开头拉取
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_openid: Option<String>,
}

/// 黑名单列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistResponse {
    /// 黑名单总人数
    pub total: i32,
    /// 拉取的 OPENID 个数
    pub count: i32,
    /// 列表数据
    #[serde(default)]
    pub data: Option<BlacklistData>,
    /// 拉取列表的最后一个用户的 OPENID
    pub next_openid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistData {
    pub openid: Vec<String>,
}

/// 转换 openid 请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeOpenIdArgs {
    /// 旧账号的原始id，注意是账号原始id，不是appid
    pub from_appid: String,
    /// 原账号用户列表（这些用户必须是当前用户关注时迁移过来的），每次最多100个openid
    pub openid_list: Vec<String>,
}

impl ChangeOpenIdArgs {
    pub fn new(from_appid: impl Into<String>, openid_list: Vec<String>) -> Self {
        Self {
            from_appid: from_appid.into(),
            openid_list,
        }
    }

    /// 验证参数
    pub fn validate(&self) -> Result<()> {
        if self.from_appid.is_empty() {
            return Err(Error::InvalidParameter(
                "from_appid 不能为空".to_string(),
            ));
        }
        if self.openid_list.is_empty() {
            return Err(Error::InvalidParameter(
                "openid_list 不能为空".to_string(),
            ));
        }
        if self.openid_list.len() > 100 {
            return Err(Error::InvalidParameter(
                "openid_list 最多100个".to_string(),
            ));
        }
        Ok(())
    }
}

/// 转换 openid 结果项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeOpenIdResult {
    /// 旧 openid
    pub ori_openid: String,
    /// 新 openid
    pub new_openid: String,
    /// 错误描述
    pub err_msg: String,
}

/// 转换 openid 响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeOpenIdResponse {
    pub errcode: i32,
    pub errmsg: String,
    #[serde(default)]
    pub result_list: Vec<ChangeOpenIdResult>,
}

impl ChangeOpenIdResponse {
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }
}

impl User {
    // ========================================
    // 用户信息
    // ========================================

    /// 获取用户基本信息（包括UnionID机制）
    ///
    /// 开发者可通过OpenID来获取用户基本信息。
    pub async fn get_user_info(&self, args: UserInfoArgs) -> Result<UserInfoResponse> {
        debug!("get user info openid: {}", &args.openid);

        let mut query = serde_json::json!({
            "access_token": self.client.token().await?,
            "openid": args.openid
        });

        if let Some(lang) = args.lang {
            query["lang"] = serde_json::Value::String(lang);
        }

        let request = RequestBuilder::new(constants::MP_USER_INFO_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<UserInfoResponse>()
    }

    /// 批量获取用户基本信息
    ///
    /// 开发者可通过该接口来批量获取用户基本信息，最多支持一次拉取100条。
    pub async fn batch_get_user_info(
        &self,
        args: BatchUserInfoArgs,
    ) -> Result<BatchUserInfoResponse> {
        debug!("batch get user info count: {}", args.user_list.len());

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(BatchUserInfoBody {
            user_list: args.user_list,
        })?;

        let request = RequestBuilder::new(constants::MP_USER_BATCH_INFO_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<BatchUserInfoResponse>()
    }

    /// 获取关注用户列表
    ///
    /// 公众号可通过本接口来获取账号的粉丝列表。粉丝列表内的粉丝是按用户关注的时间顺序排列的。
    ///
    /// # 参数
    ///
    /// - `next_openid`: 第一个拉取的OPENID，不填默认从头开始拉取
    pub async fn get_followers(&self, next_openid: Option<&str>) -> Result<GetFollowersResponse> {
        debug!("get followers next_openid: {:?}", next_openid);

        let mut query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        if let Some(openid) = next_openid {
            query["next_openid"] = serde_json::Value::String(openid.to_string());
        }

        let request = RequestBuilder::new(constants::MP_USER_GET_END_POINT)
            .method(Method::GET)
            .query(query)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<GetFollowersResponse>()
    }

    /// 设置用户备注名
    ///
    /// 公众号开发者可以通过该接口对指定用户设置备注名。该接口暂时仅对已微信认证的服务号开放。
    pub async fn update_remark(&self, args: UserRemarkArgs) -> Result<()> {
        debug!("update remark openid: {}", &args.openid);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_USER_UPDATE_REMARK_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    // ========================================
    // 黑名单管理
    // ========================================

    /// 拉黑用户
    ///
    /// 公众号可通过该接口来拉黑一批用户，黑名单列表由一串 OpenID 组成。
    pub async fn batch_blacklist(&self, args: OpenidListArgs) -> Result<()> {
        debug!("batch blacklist count: {}", args.openid_list.len());

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_USER_BLACKLIST_ADD_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 取消拉黑用户
    ///
    /// 公众号可通过该接口来取消拉黑一批用户。
    pub async fn batch_unblacklist(&self, args: OpenidListArgs) -> Result<()> {
        debug!("batch unblacklist count: {}", args.openid_list.len());

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_USER_BLACKLIST_REMOVE_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        let _ = response.to_json::<serde_json::Value>()?;
        Ok(())
    }

    /// 获取黑名单列表
    ///
    /// 公众号可通过该接口来获取账号的黑名单列表。
    ///
    /// # 参数
    ///
    /// - `begin_openid`: 起始的 openid，为空默认从开头拉取
    pub async fn get_blacklist(&self, begin_openid: Option<&str>) -> Result<BlacklistResponse> {
        debug!("get blacklist begin_openid: {:?}", begin_openid);

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::json!({
            "begin_openid": begin_openid.unwrap_or("")
        });

        let request = RequestBuilder::new(constants::MP_USER_BLACKLIST_GET_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<BlacklistResponse>()
    }

    // ========================================
    // openid 转换
    // ========================================

    /// 转换 openid
    ///
    /// 当一个用户关注的公众号A迁移到公众号B时，该用户在A下的openid与在B下的openid是不同的。
    /// 本接口用于将A下的openid转换为B下的openid。
    pub async fn change_openid(&self, args: ChangeOpenIdArgs) -> Result<ChangeOpenIdResponse> {
        debug!("change openid from_appid: {}", &args.from_appid);

        args.validate()?;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(args)?;

        let request = RequestBuilder::new(constants::MP_USER_CHANGE_OPENID_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        response.to_json::<ChangeOpenIdResponse>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_info_response() {
        let json = r#"
        {
            "subscribe": 1,
            "openid": "o6_bmjrPTlm6_2sgVt7hMZOPfL2M",
            "language": "zh_CN",
            "subscribe_time": 1382694957,
            "unionid": " o6_bmasdasdsad6_2sgVt7hMZOPfL",
            "remark": "",
            "groupid": 0,
            "tagid_list": [128, 2],
            "subscribe_scene": "ADD_SCENE_QR_CODE",
            "qr_scene": 98765,
            "qr_scene_str": ""
        }"#;

        let result: UserInfoResponse = serde_json::from_str(json).unwrap();
        assert_eq!(result.subscribe, 1);
        assert!(result.is_subscribed());
        assert_eq!(result.openid, "o6_bmjrPTlm6_2sgVt7hMZOPfL2M");
        assert_eq!(result.tagid_list, vec![128, 2]);
    }

    #[test]
    fn test_get_followers_response() {
        let json = r#"
        {
            "total": 2,
            "count": 2,
            "data": {"openid": ["o1", "o2"]},
            "next_openid": "o2"
        }"#;

        let result: GetFollowersResponse = serde_json::from_str(json).unwrap();
        assert_eq!(result.total, 2);
        assert_eq!(result.count, 2);
        assert_eq!(result.data.as_ref().unwrap().openid.len(), 2);
        assert_eq!(result.next_openid, "o2");
    }

    #[test]
    fn test_user_remark_args_validate() {
        let args = UserRemarkArgs::new("openid", "备注");
        assert!(args.validate().is_ok());

        let args = UserRemarkArgs::new("", "备注");
        assert!(args.validate().is_err());

        let long_remark = "a".repeat(31);
        let args = UserRemarkArgs::new("openid", long_remark);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_openid_list_args_validate() {
        let list: Vec<String> = (0..10).map(|i| format!("o{}", i)).collect();
        let args = OpenidListArgs::new(list);
        assert!(args.validate().is_ok());

        let args = OpenidListArgs::new(vec![]);
        assert!(args.validate().is_err());

        let many: Vec<String> = (0..21).map(|i| format!("o{}", i)).collect();
        let args = OpenidListArgs::new(many);
        assert!(args.validate().is_err());
    }

    #[test]
    fn test_blacklist_response() {
        let json = r#"
        {
            "total": 3,
            "count": 3,
            "data": {"openid": ["o1", "o2", "o3"]},
            "next_openid": "o3"
        }"#;

        let result: BlacklistResponse = serde_json::from_str(json).unwrap();
        assert_eq!(result.total, 3);
        assert_eq!(result.data.as_ref().unwrap().openid.len(), 3);
    }

    #[test]
    fn test_change_openid_response() {
        let json = r#"
        {
            "errcode": 0,
            "errmsg": "ok",
            "result_list": [
                {"ori_openid": "o1", "new_openid": "n1", "err_msg": ""},
                {"ori_openid": "o2", "new_openid": "n2", "err_msg": ""}
            ]
        }"#;

        let result: ChangeOpenIdResponse = serde_json::from_str(json).unwrap();
        assert!(result.is_success());
        assert_eq!(result.result_list.len(), 2);
        assert_eq!(result.result_list[0].ori_openid, "o1");
        assert_eq!(result.result_list[0].new_openid, "n1");
    }

    #[test]
    fn test_batch_user_info_args_validate() {
        let items: Vec<UserInfoItem> = (0..10)
            .map(|i| UserInfoItem {
                openid: format!("o{}", i),
                lang: None,
            })
            .collect();
        let args = BatchUserInfoArgs::new(items);
        assert!(args.validate().is_ok());

        let args = BatchUserInfoArgs::new(vec![]);
        assert!(args.validate().is_err());

        let many: Vec<UserInfoItem> = (0..101)
            .map(|i| UserInfoItem {
                openid: format!("o{}", i),
                lang: None,
            })
            .collect();
        let args = BatchUserInfoArgs::new(many);
        assert!(args.validate().is_err());
    }
}
