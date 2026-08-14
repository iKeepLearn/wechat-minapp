//! 获取用户安全等级模块
//!
//! 根据提交的用户信息数据获取用户的安全等级 risk_rank（无需用户授权）
//!
//! # 主要功能
//!
//! - 用户风险等级评估（0-4，数字越大风险越高）
//! - 多场景支持（注册、营销作弊、UGC）
//! - 支持手机号、邮箱、IP 等多维度信息
//! - 测试模式支持
//!
//! # 使用场景
//!
//! - 新用户注册风险识别
//! - 营销活动防作弊
//! - UGC 内容发布风控
//!
//! # 风险等级说明
//!
//! - `0`: 风险最低
//! - `1`: 低风险
//! - `2`: 中风险
//! - `3`: 高风险
//! - `4`: 风险最高
//!
//! # 快速开始
//!
//! ```no_run
//! use wechat_minapp::WechatMinapp;
//! use wechat_minapp::minapp_security::{MinappSecurity, UserRiskRankArgs, RiskScene};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = WechatMinapp::new("app_id", "secret");
//!     let security = MinappSecurity::new(client);
//!
//!     let args = UserRiskRankArgs::builder()
//!         .openid("user_openid")
//!         .scene(RiskScene::Register)
//!         .client_ip("192.168.1.1")
//!         .build()?;
//!
//!     let result = security.get_user_risk_rank(&args).await?;
//!     println!("风险等级: {:?}", result.risk_rank);
//!
//!     Ok(())
//! }
//! ```

use super::MinappSecurity;
use crate::constants;
use serde::{Deserialize, Serialize};
use tracing::debug;
use wechat_core::utils::{RequestBuilder, ResponseExt};
use wechat_core::{Error, Result};

/// 用户风险等级检测场景
///
/// # 场景说明
///
/// - **Register**: 注册场景，用于新用户注册风控
/// - **Marketing**: 营销作弊场景，用于活动防刷
/// - **Ugc**: UGC 场景，用于内容发布风控
#[derive(Debug, Serialize, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum RiskScene {
    /// 注册
    Register = 0,
    /// 营销作弊
    Marketing = 1,
    /// UGC
    Ugc = 2,
}

impl RiskScene {
    /// 从数值创建场景
    pub fn from_value(value: u8) -> Option<Self> {
        match value {
            0 => Some(RiskScene::Register),
            1 => Some(RiskScene::Marketing),
            2 => Some(RiskScene::Ugc),
            _ => None,
        }
    }

    /// 获取场景描述
    pub fn description(&self) -> &'static str {
        match self {
            RiskScene::Register => "注册",
            RiskScene::Marketing => "营销作弊",
            RiskScene::Ugc => "UGC",
        }
    }
}

/// 用户风险等级
///
/// 合法值为 0-4，数字越大风险越高。
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum RiskRank {
    /// 风险最低
    Level0 = 0,
    /// 低风险
    Level1 = 1,
    /// 中风险
    Level2 = 2,
    /// 高风险
    Level3 = 3,
    /// 风险最高
    Level4 = 4,
}

impl RiskRank {
    /// 从数值创建风险等级
    pub fn from_value(value: u8) -> Option<Self> {
        match value {
            0 => Some(RiskRank::Level0),
            1 => Some(RiskRank::Level1),
            2 => Some(RiskRank::Level2),
            3 => Some(RiskRank::Level3),
            4 => Some(RiskRank::Level4),
            _ => None,
        }
    }

    /// 获取风险等级描述
    pub fn description(&self) -> &'static str {
        match self {
            RiskRank::Level0 => "风险最低",
            RiskRank::Level1 => "低风险",
            RiskRank::Level2 => "中风险",
            RiskRank::Level3 => "高风险",
            RiskRank::Level4 => "风险最高",
        }
    }

    /// 检查是否为低风险（0或1）
    pub fn is_low_risk(&self) -> bool {
        matches!(self, RiskRank::Level0 | RiskRank::Level1)
    }

    /// 检查是否为高风险（3或4）
    pub fn is_high_risk(&self) -> bool {
        matches!(self, RiskRank::Level3 | RiskRank::Level4)
    }
}

/// 获取用户安全等级请求参数
///
/// # 字段说明
///
/// - `appid`: 小程序 appid（自动填充，无需手动设置）
/// - `openid`: 用户 openid
/// - `scene`: 场景值
/// - `client_ip`: 用户访问源 IP
/// - `mobile_no`: 用户手机号（可选）
/// - `email_address`: 用户邮箱地址（可选）
/// - `extended_info`: 额外补充信息（可选）
/// - `is_test`: 是否为测试调用（可选，默认 false）
#[derive(Debug, Serialize, Clone)]
pub struct UserRiskRankArgs {
    /// 小程序 appid
    pub appid: String,
    /// 用户的 openid
    pub openid: String,
    /// 场景值
    pub scene: RiskScene,
    /// 用户手机号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_no: Option<String>,
    /// 用户访问源 ip
    pub client_ip: String,
    /// 用户邮箱地址
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    /// 额外补充信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_info: Option<String>,
    /// 是否为测试调用
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_test: Option<bool>,
}

/// UserRiskRankArgs 构建器
#[derive(Debug, Default)]
pub struct UserRiskRankArgsBuilder {
    openid: Option<String>,
    scene: Option<RiskScene>,
    mobile_no: Option<String>,
    client_ip: Option<String>,
    email_address: Option<String>,
    extended_info: Option<String>,
    is_test: Option<bool>,
}

impl UserRiskRankArgsBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置用户 openid
    pub fn openid(mut self, openid: impl Into<String>) -> Self {
        self.openid = Some(openid.into());
        self
    }

    /// 设置场景
    pub fn scene(mut self, scene: RiskScene) -> Self {
        self.scene = Some(scene);
        self
    }

    /// 设置用户手机号
    pub fn mobile_no(mut self, mobile_no: impl Into<String>) -> Self {
        self.mobile_no = Some(mobile_no.into());
        self
    }

    /// 设置用户访问源 IP
    pub fn client_ip(mut self, client_ip: impl Into<String>) -> Self {
        self.client_ip = Some(client_ip.into());
        self
    }

    /// 设置用户邮箱地址
    pub fn email_address(mut self, email_address: impl Into<String>) -> Self {
        self.email_address = Some(email_address.into());
        self
    }

    /// 设置额外补充信息
    pub fn extended_info(mut self, extended_info: impl Into<String>) -> Self {
        self.extended_info = Some(extended_info.into());
        self
    }

    /// 设置是否为测试调用
    pub fn is_test(mut self, is_test: bool) -> Self {
        self.is_test = Some(is_test);
        self
    }

    /// 构建 UserRiskRankArgs，验证必填字段
    pub fn build(self) -> Result<UserRiskRankArgs> {
        let openid = self
            .openid
            .ok_or_else(|| Error::InvalidParameter("openid 是必填参数".to_string()))?;

        let scene = self
            .scene
            .ok_or_else(|| Error::InvalidParameter("scene 是必填参数".to_string()))?;

        let client_ip = self
            .client_ip
            .ok_or_else(|| Error::InvalidParameter("client_ip 是必填参数".to_string()))?;

        if client_ip.is_empty() {
            return Err(Error::InvalidParameter(
                "client_ip 不能为空".to_string(),
            ));
        }

        if openid.is_empty() {
            return Err(Error::InvalidParameter("openid 不能为空".to_string()));
        }

        Ok(UserRiskRankArgs {
            appid: String::new(), // 将在调用时自动填充
            openid,
            scene,
            mobile_no: self.mobile_no,
            client_ip,
            email_address: self.email_address,
            extended_info: self.extended_info,
            is_test: self.is_test,
        })
    }
}

impl UserRiskRankArgs {
    /// 创建构建器
    pub fn builder() -> UserRiskRankArgsBuilder {
        UserRiskRankArgsBuilder::new()
    }

    /// 快速创建基本参数
    pub fn new(
        openid: impl Into<String>,
        scene: RiskScene,
        client_ip: impl Into<String>,
    ) -> Self {
        Self {
            appid: String::new(),
            openid: openid.into(),
            scene,
            mobile_no: None,
            client_ip: client_ip.into(),
            email_address: None,
            extended_info: None,
            is_test: None,
        }
    }

    /// 验证参数是否有效
    pub fn validate(&self) -> Result<()> {
        if self.openid.is_empty() {
            return Err(Error::InvalidParameter("openid 不能为空".to_string()));
        }
        if self.client_ip.is_empty() {
            return Err(Error::InvalidParameter(
                "client_ip 不能为空".to_string(),
            ));
        }
        Ok(())
    }

    /// 检查是否为测试调用
    pub fn is_test_mode(&self) -> bool {
        self.is_test.unwrap_or(false)
    }
}

/// 获取用户安全等级响应
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct UserRiskRankResult {
    /// 错误码
    pub errcode: i32,
    /// 错误信息
    pub errmsg: String,
    /// 用户风险等级，合法值为 0,1,2,3,4，数字越大风险越高
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_rank: Option<u8>,
    /// 唯一请求标识，标记单次请求
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unoin_id: Option<i64>,
}

impl UserRiskRankResult {
    /// 检查请求是否成功（errcode 为 0）
    pub fn is_success(&self) -> bool {
        self.errcode == 0
    }

    /// 获取风险等级枚举
    pub fn get_risk_rank(&self) -> Option<RiskRank> {
        self.risk_rank.and_then(RiskRank::from_value)
    }

    /// 检查是否为低风险（0 或 1）
    pub fn is_low_risk(&self) -> bool {
        self.get_risk_rank().map(|r| r.is_low_risk()).unwrap_or(false)
    }

    /// 检查是否为高风险（3 或 4）
    pub fn is_high_risk(&self) -> bool {
        self.get_risk_rank().map(|r| r.is_high_risk()).unwrap_or(false)
    }
}

impl MinappSecurity {
    /// 获取用户安全等级
    ///
    /// 根据提交的用户信息数据获取用户的安全等级 risk_rank（无需用户授权）。
    ///
    /// # 参数
    ///
    /// - `args`: 用户安全等级检测参数
    ///
    /// # 返回
    ///
    /// 成功返回 `Ok(UserRiskRankResult)`，包含 risk_rank（0-4，数字越大风险越高）
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use wechat_minapp::WechatMinapp;
    /// use wechat_minapp::minapp_security::{MinappSecurity, UserRiskRankArgs, RiskScene};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = WechatMinapp::new("app_id", "secret");
    ///     let security = MinappSecurity::new(client);
    ///
    ///     let args = UserRiskRankArgs::builder()
    ///         .openid("user_openid")
    ///         .scene(RiskScene::Ugc)
    ///         .client_ip("192.168.1.1")
    ///         .mobile_no("13800138000")
    ///         .build()?;
    ///
    ///     let result = security.get_user_risk_rank(&args).await?;
    ///
    ///     if result.is_high_risk() {
    ///         println!("高风险用户，需加强验证");
    ///     }
    ///
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # API 文档
    ///
    /// [获取用户安全等级](https://developers.weixin.qq.com/miniprogram/dev/server/API/sec-center/safety-control-capability/api_getuserriskrank.html)
    pub async fn get_user_risk_rank(&self, args: &UserRiskRankArgs) -> Result<UserRiskRankResult> {
        debug!("get_user_risk_rank args: {:?}", &args);

        args.validate()?;

        let appid = self.client.app_config().app_id;

        let query = serde_json::json!({
            "access_token": self.client.token().await?
        });

        let body = serde_json::to_value(UserRiskRankArgs {
            appid,
            openid: args.openid.clone(),
            scene: args.scene,
            mobile_no: args.mobile_no.clone(),
            client_ip: args.client_ip.clone(),
            email_address: args.email_address.clone(),
            extended_info: args.extended_info.clone(),
            is_test: args.is_test,
        })?;

        let request = RequestBuilder::new(constants::GET_USER_RISK_RANK_END_POINT)
            .query(query)
            .body(body)
            .build()?;

        let client = &self.client.core.client;
        let response = client.execute(request).await?;

        debug!("response: {:#?}", response);
        response.to_json::<UserRiskRankResult>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_risk_scene_enum() {
        assert_eq!(RiskScene::from_value(0), Some(RiskScene::Register));
        assert_eq!(RiskScene::from_value(1), Some(RiskScene::Marketing));
        assert_eq!(RiskScene::from_value(2), Some(RiskScene::Ugc));
        assert_eq!(RiskScene::from_value(3), None);
        assert_eq!(RiskScene::Register.description(), "注册");
        assert_eq!(RiskScene::Marketing.description(), "营销作弊");
        assert_eq!(RiskScene::Ugc.description(), "UGC");
    }

    #[test]
    fn test_risk_rank_enum() {
        assert_eq!(RiskRank::from_value(0), Some(RiskRank::Level0));
        assert_eq!(RiskRank::from_value(4), Some(RiskRank::Level4));
        assert_eq!(RiskRank::from_value(5), None);
        assert_eq!(RiskRank::Level0.description(), "风险最低");
        assert_eq!(RiskRank::Level4.description(), "风险最高");

        assert!(RiskRank::Level0.is_low_risk());
        assert!(RiskRank::Level1.is_low_risk());
        assert!(!RiskRank::Level2.is_low_risk());

        assert!(RiskRank::Level3.is_high_risk());
        assert!(RiskRank::Level4.is_high_risk());
        assert!(!RiskRank::Level2.is_high_risk());
    }

    #[test]
    fn test_args_builder() {
        let args = UserRiskRankArgs::builder()
            .openid("test_openid")
            .scene(RiskScene::Register)
            .client_ip("192.168.1.1")
            .mobile_no("13800138000")
            .email_address("test@example.com")
            .is_test(true)
            .build()
            .unwrap();

        assert_eq!(args.openid, "test_openid");
        assert_eq!(args.scene, RiskScene::Register);
        assert_eq!(args.client_ip, "192.168.1.1");
        assert_eq!(args.mobile_no.as_deref(), Some("13800138000"));
        assert_eq!(args.email_address.as_deref(), Some("test@example.com"));
        assert!(args.is_test_mode());
    }

    #[test]
    fn test_args_builder_missing_params() {
        // 缺少 openid
        let result = UserRiskRankArgs::builder()
            .scene(RiskScene::Ugc)
            .client_ip("1.1.1.1")
            .build();
        assert!(result.is_err());

        // 缺少 scene
        let result = UserRiskRankArgs::builder()
            .openid("openid")
            .client_ip("1.1.1.1")
            .build();
        assert!(result.is_err());

        // 缺少 client_ip
        let result = UserRiskRankArgs::builder()
            .openid("openid")
            .scene(RiskScene::Marketing)
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn test_result_parsing() {
        let json = r#"
        {
            "errcode": 0,
            "errmsg": "ok",
            "risk_rank": 2,
            "unoin_id": 123456
        }"#;

        let result: UserRiskRankResult = serde_json::from_str(json).unwrap();
        assert!(result.is_success());
        assert_eq!(result.risk_rank, Some(2));
        assert_eq!(result.get_risk_rank(), Some(RiskRank::Level2));
        assert!(!result.is_low_risk());
        assert!(!result.is_high_risk());
        assert_eq!(result.unoin_id, Some(123456));
    }

    #[test]
    fn test_result_high_risk() {
        let json = r#"
        {
            "errcode": 0,
            "errmsg": "ok",
            "risk_rank": 4,
            "unoin_id": 789
        }"#;

        let result: UserRiskRankResult = serde_json::from_str(json).unwrap();
        assert!(result.is_high_risk());
        assert!(!result.is_low_risk());
        assert_eq!(result.get_risk_rank(), Some(RiskRank::Level4));
    }
}
