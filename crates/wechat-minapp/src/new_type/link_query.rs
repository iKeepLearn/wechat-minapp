use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// URL Scheme / URL Link query 最大长度
const MAX_LINK_QUERY_LEN: usize = 1024;

/// query 合法字符集：数字、大小写英文以及部分特殊字符
const VALID_QUERY_CHARS: &str =
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!#$&'()*+,/:;=?@-._~%";

/// 页面 query 验证错误
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LinkQueryError {
    #[error("query 最大长度 1024 个字符")]
    TooLong,
    #[error("query 包含非法字符: {0}")]
    InvalidChar(char),
}

/// 小程序 scheme / URL Link 的 query 字符串
///
/// 最大 1024 个字符，只支持数字、大小写英文以及部分特殊字符：
/// `!#$&'()*+,/:;=?@-._~%`
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LinkQuery(String);

impl LinkQuery {
    /// 创建并验证 query
    pub fn new(query: impl Into<String>) -> Result<Self, LinkQueryError> {
        let query = query.into();
        if query.len() > MAX_LINK_QUERY_LEN {
            return Err(LinkQueryError::TooLong);
        }
        for c in query.chars() {
            if !VALID_QUERY_CHARS.contains(c) {
                return Err(LinkQueryError::InvalidChar(c));
            }
        }
        Ok(Self(query))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl FromStr for LinkQuery {
    type Err = LinkQueryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<&str> for LinkQuery {
    type Error = LinkQueryError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for LinkQuery {
    type Error = LinkQueryError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<LinkQuery> for String {
    fn from(value: LinkQuery) -> Self {
        value.0
    }
}

impl fmt::Display for LinkQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for LinkQuery {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for LinkQuery {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_link_query_validation() {
        assert!(LinkQuery::new("a=1&b=2").is_ok());
        assert!(LinkQuery::new("").is_ok());
        assert!(LinkQuery::new("a".repeat(1025)).is_err());
        assert!(LinkQuery::new("包含中文").is_err());
    }
}
