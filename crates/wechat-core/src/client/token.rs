use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

#[derive(Clone, Serialize)]
pub struct AccessToken {
    pub value: String,
    pub expires_at: Timestamp,
}

impl AccessToken {
    pub fn new(value: impl Into<String>, expires_at: Timestamp) -> Self {
        Self {
            value: value.into(),
            expires_at,
        }
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessToken")
            .field("value", &"********")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Clone, Debug)]
pub struct TokenSnapshot {
    pub token: AccessToken,
    pub generation: u64,
}

#[derive(Clone, Debug)]
pub struct TokenPolicy {
    pub refresh_before: SignedDuration,
    pub failure_cooldown: SignedDuration,
    pub max_failure_cooldown: SignedDuration,
}

impl Default for TokenPolicy {
    fn default() -> Self {
        Self {
            refresh_before: SignedDuration::from_mins(5),
            failure_cooldown: SignedDuration::from_millis(500),
            max_failure_cooldown: SignedDuration::from_secs(30),
        }
    }
}

pub(crate) fn is_token_valid_at(
    token: &AccessToken,
    refresh_before: SignedDuration,
    now: Timestamp,
) -> bool {
    let remaining = token.expires_at - now;
    remaining > refresh_before
}

#[derive(Deserialize)]
pub(crate) struct AccessTokenWire {
    pub access_token: String,
    #[serde(
        deserialize_with = "deserialize_expires_at",
        rename = "expires_in"
    )]
    pub expires_at: Timestamp,
}

fn deserialize_expires_at<'de, D>(deserializer: D) -> std::result::Result<Timestamp, D::Error>
where
    D: Deserializer<'de>,
{
    let seconds = i64::deserialize(deserializer)?;
    let ttl = SignedDuration::from_secs(seconds);
    Timestamp::now()
        .checked_add(ttl)
        .map_err(serde::de::Error::custom)
}

impl AccessTokenWire {
    pub fn into_access_token(self) -> AccessToken {
        AccessToken::new(self.access_token, self.expires_at)
    }
}
