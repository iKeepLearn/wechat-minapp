#[cfg(feature = "crypto")]
use aes::cipher::block_padding::Error as UnpadError;
#[cfg(feature = "crypto")]
use base64::DecodeError as Base64DecodeError;
#[cfg(feature = "crypto")]
use hmac::digest::InvalidLength as DigestInvalidLength;
use http::Error as HttpError;
#[cfg(feature = "reqwest-client")]
use reqwest::Error as ReqwestError;
use serde_json::Error as SerdeJsonError;

pub type Result<T> = std::result::Result<T, Error>;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ErrorCode(i32);

#[allow(non_upper_case_globals)]
impl ErrorCode {
    pub const System: Self = Self(-1);
    pub const InvalidCredential: Self = Self(40001);
    pub const InvalidGrantType: Self = Self(40002);
    pub const InvalidAppId: Self = Self(40013);
    pub const InvalidCode: Self = Self(40014);
    pub const InvalidParameter: Self = Self(40003);
    pub const InvalidSecret: Self = Self(40125);
    pub const ForbiddenIp: Self = Self(89503);
    pub const CodeBlocked: Self = Self(89506);
    pub const SecretFrozen: Self = Self(89507);
    pub const MissingAccessToken: Self = Self(41001);
    pub const MissingAppId: Self = Self(41002);
    pub const MissingSecret: Self = Self(41004);
    pub const MissingCode: Self = Self(41008);
    pub const RequiredPostMethod: Self = Self(43002);
    pub const DailyRequestLimitExceeded: Self = Self(45009);
    pub const RateLimitExceeded: Self = Self(45011);
    pub const ForbiddenToken: Self = Self(48001);
    pub const AccountFrozen: Self = Self(50001);
    pub const ThirdPartyToken: Self = Self(61007);
    pub const SessionKeyNotExistedOrExpired: Self = Self(87009);
    pub const InvalidSignatureMethod: Self = Self(930052);
    pub const InvalidSignature: Self = Self(930053);
    pub const ConfirmRequired: Self = Self(941000);
    pub const RequestDeniedOneDay: Self = Self(100001);
    pub const RequestDeniedOneHour: Self = Self(100002);
    pub const InvalidUrl: Self = Self(40066);
    pub const InvalidPageTitle: Self = Self(40225);
    pub const ReachMaxLongTimeQuotaLimit: Self = Self(85400);
    pub const NotHavePermission: Self = Self(43104);

    pub const fn new(code: i32) -> Self {
        Self(code)
    }

    pub const fn value(self) -> i32 {
        self.0
    }

    pub fn description(self) -> Option<&'static str> {
        match self {
            Self::System => Some("系统繁忙，此时请开发者稍候再试"),
            Self::InvalidCredential => Some(
                "access_token超时，请检查access_token的有效期，或查看是否基础支持获取access_token的接口调用了两次",
            ),
            Self::InvalidGrantType => Some("不合法的grant_type"),
            Self::InvalidAppId => {
                Some("不合法的AppID，请开发者检查AppID的正确性，避免异常字符，注意大小写")
            }
            Self::InvalidCode => Some("不合法的凭证类型"),
            Self::InvalidParameter => Some("不合法的参数"),
            Self::InvalidSecret => Some("不合法的secret"),
            Self::ForbiddenIp => Some("调用接口的IP地址不在白名单中"),
            Self::CodeBlocked => {
                Some("调用接口的IP地址不在白名单中，请在公众号/小程序后台设置白名单")
            }
            Self::SecretFrozen => Some("该AppSecret已被冻结，请前往公众平台解冻后重试"),
            Self::MissingAccessToken => Some("缺少access_token参数"),
            Self::MissingAppId => Some("缺少appid参数"),
            Self::MissingSecret => Some("缺少secret参数"),
            Self::MissingCode => Some("缺少code参数"),
            Self::RequiredPostMethod => Some("需要POST请求"),
            Self::DailyRequestLimitExceeded => Some("接口调用超过每日限额"),
            Self::RateLimitExceeded => Some("接口调用频率超过限制"),
            Self::ForbiddenToken => Some("调用接口无权限或token失效"),
            Self::AccountFrozen => Some("账号已被冻结"),
            Self::ThirdPartyToken => Some("第三方平台token无效"),
            Self::SessionKeyNotExistedOrExpired => Some("session_key不存在或者已过期"),
            Self::InvalidSignatureMethod => Some("不支持的签名方法"),
            Self::InvalidSignature => Some("签名无效"),
            Self::ConfirmRequired => Some("需要用户确认"),
            Self::RequestDeniedOneDay => Some("当天请求次数已达上限"),
            Self::RequestDeniedOneHour => Some("一小时内请求次数已达上限"),
            Self::InvalidUrl => Some("url不存在，即，已发布小程序没有对应url"),
            Self::InvalidPageTitle => Some("无效的页面标题"),
            Self::ReachMaxLongTimeQuotaLimit => {
                Some("长期有效Scheme或short link达到生成上限10万，不可再生成。")
            }
            Self::NotHavePermission => Some(
                "没有调用权限，目前只开放给电商类目（具体包含以下一级类目：电商平台、商家自营、跨境电商）",
            ),
            _ => None,
        }
    }
}

impl From<i32> for ErrorCode {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<ErrorCode> for i32 {
    fn from(value: ErrorCode) -> Self {
        value.0
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.description() {
            Some(description) => f.write_str(description),
            None => write!(f, "unknown error code: {}", self.0),
        }
    }
}

impl Serialize for ErrorCode {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_i32(self.0)
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        i32::deserialize(deserializer).map(Self)
    }
}

#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("system error: {0}")]
    System(String),
    #[error("invalid credential: {0}")]
    InvalidCredential(String),
    #[error("invalid grant type: {0}")]
    InvalidGrantType(String),
    #[error("invalid app id: {0}")]
    InvalidAppId(String),
    #[error("invalid code: {0}")]
    InvalidCode(String),
    #[error("invalid parameter: {0}")]
    InvalidParameter(String),
    #[error("invalid secret: {0}")]
    InvalidSecret(String),
    #[error("forbidden ip: {0}")]
    ForbiddenIp(String),
    #[error("code blocked: {0}")]
    CodeBlocked(String),
    #[error("secret frozen: {0}")]
    SecretFrozen(String),
    #[error("missing access token: {0}")]
    MissingAccessToken(String),
    #[error("missing app id: {0}")]
    MissingAppId(String),
    #[error("missing secret: {0}")]
    MissingSecret(String),
    #[error("missing code: {0}")]
    MissingCode(String),
    #[error("required post method: {0}")]
    RequiredPostMethod(String),
    #[error("daily request limit exceeded: {0}")]
    DailyRequestLimitExceeded(String),
    #[error("rate limit exceeded: {0}")]
    RateLimitExceeded(String),
    #[error("forbidden token: {0}")]
    ForbiddenToken(String),
    #[error("account frozen: {0}")]
    AccountFrozen(String),
    #[error("third party token: {0}")]
    ThirdPartyToken(String),
    #[error("session key not existed or expired: {0}")]
    SessionKeyNotExistedOrExpired(String),
    #[error("invalid signature method: {0}")]
    InvalidSignatureMethod(String),
    #[error("invalid signature: {0}")]
    InvalidSignature(String),
    #[error("confirm required: {0}")]
    ConfirmRequired(String),
    #[error("request denied one day: {0}")]
    RequestDeniedOneDay(String),
    #[error("request denied one hour: {0}")]
    RequestDeniedOneHour(String),
    #[error("invalid url: {0}")]
    InvalidUrl(String),
    #[error("invalid page title: {0}")]
    InvalidPageTitle(String),
    #[error("reach max long time quota limit: {0}")]
    ReachMaxLongTimeQuotaLimit(String),
    #[error("not have permission: {0}")]
    NotHavePermission(String),

    #[cfg(feature = "crypto")]
    #[error("unpad error: {0}")]
    Unpad(#[from] UnpadError),

    #[cfg(feature = "crypto")]
    #[error("cipher/hmac invalid key length: {0}")]
    InvalidKeyLength(#[from] DigestInvalidLength),

    #[cfg(feature = "crypto")]
    #[error("base64 decode error: {0}")]
    Base64Decode(#[from] Base64DecodeError),

    #[cfg(feature = "reqwest-client")]
    #[error("reqwest: {0}")]
    Reqwest(#[from] ReqwestError),

    #[error("json error: {0}")]
    SerdeJson(#[from] SerdeJsonError),

    #[error("internal error: {0}")]
    InternalServer(String),

    #[error("http: {0}")]
    Http(#[from] HttpError),

    #[error("url parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("unknown api error ({code}): {message}")]
    UnknownApi { code: i32, message: String },
}

impl From<(ErrorCode, String)> for Error {
    fn from((code, message): (ErrorCode, String)) -> Self {
        match code {
            ErrorCode::System => Error::System(message),
            ErrorCode::InvalidCredential => Error::InvalidCredential(message),
            ErrorCode::InvalidGrantType => Error::InvalidGrantType(message),
            ErrorCode::InvalidAppId => Error::InvalidAppId(message),
            ErrorCode::InvalidCode => Error::InvalidCode(message),
            ErrorCode::InvalidParameter => Error::InvalidParameter(message),
            ErrorCode::InvalidSecret => Error::InvalidSecret(message),
            ErrorCode::ForbiddenIp => Error::ForbiddenIp(message),
            ErrorCode::CodeBlocked => Error::CodeBlocked(message),
            ErrorCode::SecretFrozen => Error::SecretFrozen(message),
            ErrorCode::MissingAccessToken => Error::MissingAccessToken(message),
            ErrorCode::MissingAppId => Error::MissingAppId(message),
            ErrorCode::MissingSecret => Error::MissingSecret(message),
            ErrorCode::MissingCode => Error::MissingCode(message),
            ErrorCode::RequiredPostMethod => Error::RequiredPostMethod(message),
            ErrorCode::DailyRequestLimitExceeded => Error::DailyRequestLimitExceeded(message),
            ErrorCode::RateLimitExceeded => Error::RateLimitExceeded(message),
            ErrorCode::ForbiddenToken => Error::ForbiddenToken(message),
            ErrorCode::AccountFrozen => Error::AccountFrozen(message),
            ErrorCode::ThirdPartyToken => Error::ThirdPartyToken(message),
            ErrorCode::SessionKeyNotExistedOrExpired => {
                Error::SessionKeyNotExistedOrExpired(message)
            }
            ErrorCode::InvalidSignatureMethod => Error::InvalidSignatureMethod(message),
            ErrorCode::InvalidSignature => Error::InvalidSignature(message),
            ErrorCode::ConfirmRequired => Error::ConfirmRequired(message),
            ErrorCode::RequestDeniedOneDay => Error::RequestDeniedOneDay(message),
            ErrorCode::RequestDeniedOneHour => Error::RequestDeniedOneHour(message),
            ErrorCode::InvalidUrl => Error::InvalidUrl(message),
            ErrorCode::InvalidPageTitle => Error::InvalidPageTitle(message),
            ErrorCode::ReachMaxLongTimeQuotaLimit => Error::ReachMaxLongTimeQuotaLimit(message),
            ErrorCode::NotHavePermission => Error::NotHavePermission(message),

            _ => Error::UnknownApi {
                code: code.value(),
                message,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_code_to_error_mapping() {
        assert!(matches!(
            Error::from((ErrorCode::InvalidUrl, "bad url".to_string())),
            Error::InvalidUrl(msg) if msg == "bad url"
        ));
        assert!(matches!(
            Error::from((ErrorCode::InvalidPageTitle, "bad title".to_string())),
            Error::InvalidPageTitle(msg) if msg == "bad title"
        ));
        assert!(matches!(
            Error::from((ErrorCode::ReachMaxLongTimeQuotaLimit, "quota full".to_string())),
            Error::ReachMaxLongTimeQuotaLimit(msg) if msg == "quota full"
        ));
        assert!(matches!(
            Error::from((ErrorCode::NotHavePermission, "no perm".to_string())),
            Error::NotHavePermission(msg) if msg == "no perm"
        ));
    }

    #[cfg(test)]
    mod error_code_tests {
        use super::*;

        #[test]
        fn known_error_code() {
            let code = ErrorCode::from(40066);

            assert_eq!(code, ErrorCode::InvalidUrl);
            assert_eq!(code.value(), 40066);
            assert_eq!(code.to_string(), "url不存在，即，已发布小程序没有对应url");
        }

        #[test]
        fn unknown_error_code() {
            let code: ErrorCode = serde_json::from_str("999999").unwrap();

            assert_eq!(code.value(), 999999);
            assert_eq!(code.description(), None);
            assert_eq!(code.to_string(), "unknown error code: 999999");

            let error = Error::from((code, "unknown".to_string()));

            assert!(matches!(
                error,
                Error::UnknownApi {
                    code: 999999,
                    message,
                } if message == "unknown"
            ));
        }

        #[test]
        fn serialize_error_code() {
            let code = ErrorCode::InvalidUrl;

            assert_eq!(serde_json::to_string(&code).unwrap(), "40066");
        }
    }
}
