use crate::new_type::{LinkPath, LinkQuery};
use crate::qr::MinappEnvVersion;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use wechat_core::{Error, Result};

/// 失效类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum ExpireType {
    /// 指定时间戳后失效
    ExpireTime = 0,
    /// 间隔指定天数后失效
    ExpireInterval = 1,
}

/// 查询类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum QueryType {
    /// 查询 link/scheme 信息
    Info = 0,
    /// 查询每天剩余访问次数
    Quota = 1,
}

/// 额度信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaInfo {
    /// URL Scheme（加密+明文）/加密 URL Link 单天剩余访问次数
    #[serde(default)]
    pub remain_visit_quota: u64,
}

/// scheme / url link 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkInfo {
    /// 小程序 appid
    #[serde(default)]
    pub appid: String,
    /// 小程序页面路径
    #[serde(default)]
    pub path: String,
    /// 小程序页面 query
    #[serde(default)]
    pub query: String,
    /// 创建时间，为 Unix 时间戳
    #[serde(default)]
    pub create_time: u64,
    /// 到期失效时间，为 Unix 时间戳，0 表示永久生效
    #[serde(default)]
    pub expire_time: u64,
    /// 要打开的小程序版本
    #[serde(default)]
    pub env_version: Option<MinappEnvVersion>,
}

/// 跳转到的目标小程序信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JumpWxa {
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    env_version: Option<MinappEnvVersion>,
}

impl JumpWxa {
    pub fn builder() -> JumpWxaBuilder {
        JumpWxaBuilder::new()
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    pub fn env_version(&self) -> Option<&MinappEnvVersion> {
        self.env_version.as_ref()
    }
}

/// 跳转到目标小程序信息的构建器
#[derive(Debug, Default)]
pub struct JumpWxaBuilder {
    path: Option<String>,
    query: Option<String>,
    env_version: Option<MinappEnvVersion>,
}

impl JumpWxaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn env_version(mut self, env_version: MinappEnvVersion) -> Self {
        self.env_version = Some(env_version);
        self
    }

    pub fn build(self) -> Result<JumpWxa> {
        build_jump_wxa(self.path, self.query, self.env_version)?
            .ok_or_else(|| Error::InvalidParameter("jump_wxa 不能为空".to_string()))
    }
}

pub(crate) fn build_jump_wxa(
    path: Option<String>,
    query: Option<String>,
    env_version: Option<MinappEnvVersion>,
) -> Result<Option<JumpWxa>> {
    let path = match path {
        Some(path) => Some(LinkPath::new(path)?.into_inner()),
        None => None,
    };
    let query = match query {
        Some(query) => Some(LinkQuery::new(query)?.into_inner()),
        None => None,
    };

    if path.is_none() && query.is_none() && env_version.is_none() {
        return Ok(None);
    }

    Ok(Some(JumpWxa {
        path,
        query,
        env_version,
    }))
}

pub(crate) fn validate_expire(
    is_expire: Option<bool>,
    expire_type: Option<ExpireType>,
    expire_time: Option<u64>,
    expire_interval: Option<u32>,
) -> Result<(Option<bool>, Option<ExpireType>)> {
    let has_expire_fields = expire_time.is_some() || expire_interval.is_some();
    let is_expire = match is_expire {
        Some(false) if has_expire_fields => {
            return Err(Error::InvalidParameter(
                "is_expire 为 false 时不能设置 expire_time 或 expire_interval".to_string(),
            ));
        }
        Some(value) => Some(value),
        None if has_expire_fields => Some(true),
        None => None,
    };

    let normalized_expire_type = if is_expire == Some(true) {
        Some(match expire_type {
            Some(t) => t,
            None if expire_time.is_none() && expire_interval.is_some() => {
                ExpireType::ExpireInterval
            }
            None => ExpireType::ExpireTime,
        })
    } else {
        expire_type
    };

    if is_expire == Some(true) {
        let expire_type = normalized_expire_type.unwrap_or(ExpireType::ExpireTime);
        match expire_type {
            ExpireType::ExpireTime => {
                if expire_interval.is_some() {
                    return Err(Error::InvalidParameter(
                        "expire_type 为 0 时不能设置 expire_interval".to_string(),
                    ));
                }
                match expire_time {
                    Some(0) | None => {
                        return Err(Error::InvalidParameter(
                            "expire_type 为 0 时 expire_time 必填且不能为 0".to_string(),
                        ));
                    }
                    Some(_) => {}
                }
            }
            ExpireType::ExpireInterval => {
                if expire_time.is_some() {
                    return Err(Error::InvalidParameter(
                        "expire_type 为 1 时不能设置 expire_time".to_string(),
                    ));
                }
                match expire_interval {
                    Some(1..=30) => {}
                    _ => {
                        return Err(Error::InvalidParameter(
                            "expire_type 为 1 时 expire_interval 必填且范围为 1-30 天".to_string(),
                        ));
                    }
                }
            }
        }
    }

    Ok((is_expire, normalized_expire_type))
}

pub(crate) fn validate_optional_string(
    value: Option<String>,
    field: &str,
) -> Result<Option<String>> {
    match value {
        Some(v) if v.trim().is_empty() => {
            Err(Error::InvalidParameter(format!("{field} 不能为空字符串")))
        }
        other => Ok(other),
    }
}
