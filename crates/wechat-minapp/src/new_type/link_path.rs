use super::PagePathError;
use std::fmt;
use std::str::FromStr;

/// 小程序 scheme / URL Link 页面路径
///
/// 规则：
/// - 不能为空
/// - 最大长度 1024 个字符
/// - 不能携带 query（query 请使用单独的 query 字段）
/// - 允许以 `/` 开头
/// - 不能包含系统保留参数 `scancode_time`
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LinkPath(String);

impl LinkPath {
    /// 创建并验证页面路径
    pub fn new(path: impl Into<String>) -> Result<Self, PagePathError> {
        let path = path.into();
        if path.trim().is_empty() {
            return Err(PagePathError::Empty);
        }
        if path.len() > 1024 {
            return Err(PagePathError::InvalidLength);
        }
        if path.contains('?') || path.contains('#') {
            return Err(PagePathError::ContainsParams);
        }
        if path.contains("scancode_time") {
            return Err(PagePathError::ReservedParameter);
        }

        let path_without_root = path.strip_prefix('/').unwrap_or(&path);
        if path_without_root.is_empty()
            || path_without_root.split('/').any(|segment| {
                segment.is_empty()
                    || segment.trim() != segment
                    || segment.chars().any(char::is_whitespace)
            })
        {
            return Err(PagePathError::InvalidFormat);
        }

        Ok(Self(path))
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

impl FromStr for LinkPath {
    type Err = PagePathError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl TryFrom<&str> for LinkPath {
    type Error = PagePathError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for LinkPath {
    type Error = PagePathError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<LinkPath> for String {
    fn from(value: LinkPath) -> Self {
        value.0
    }
}

impl fmt::Display for LinkPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for LinkPath {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for LinkPath {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
