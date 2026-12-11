use crate::{Error, ErrorCode, Result};
use http::{HeaderMap, HeaderValue, Method, Request, Response};
use serde::de::{self, Deserialize, DeserializeOwned, Deserializer};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use url::Url;

macro_rules! log_debug {
    ($($arg:tt)*) => {
        #[cfg(feature = "tracing")]
        ::tracing::debug!($($arg)*);
    };
}

macro_rules! log_error {
    ($($arg:tt)*) => {
        #[cfg(feature = "tracing")]
        ::tracing::error!($($arg)*);
    };
}

static BOUNDARY_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_boundary() -> String {
    let seq = BOUNDARY_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("----WechatCoreBoundary{seq:016x}")
}

fn format_query_value(val: &Value) -> String {
    match val {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

fn append_query_params(req_url: &mut Url, query: Option<&Value>) {
    let Some(Value::Object(map)) = query else {
        return;
    };

    log_debug!(
        "appending {} query parameter(s) to {}",
        map.len(),
        req_url.path()
    );
    let mut pairs = req_url.query_pairs_mut();
    for (key, val) in map {
        if val.is_null() {
            continue;
        }
        let formatted = format_query_value(val);
        pairs.append_pair(key, &formatted);
    }
}

pub fn build_request(
    uri: &str,
    method: Method,
    headers: Option<HeaderMap>,
    query: Option<Value>,
    body: Option<Value>,
) -> Result<Request<Vec<u8>>> {
    let mut req_url = Url::parse(uri)?;
    append_query_params(&mut req_url, query.as_ref());

    let mut builder = Request::builder().method(method).uri(req_url.as_str());

    if let Some(h) = headers
        && let Some(target_headers) = builder.headers_mut()
    {
        target_headers.extend(h);
    }

    let body_bytes = match body {
        Some(v) => {
            if let Some(target_headers) = builder.headers_mut()
                && !target_headers.contains_key(http::header::CONTENT_TYPE)
            {
                target_headers.insert(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json; charset=utf-8"),
                );
            }
            serde_json::to_vec(&v)?
        }
        None => Vec::new(),
    };

    Ok(builder.body(body_bytes)?)
}

pub struct MultipartField {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Vec<u8>,
}

impl MultipartField {
    pub fn new(name: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            filename: None,
            content_type: None,
            data: data.into(),
        }
    }

    pub fn filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }
}

fn validate_header_token(val: &str, field_name: &str) -> Result<()> {
    if val.contains('\r') || val.contains('\n') || val.contains('\0') {
        return Err(Error::InvalidParameter(format!(
            "invalid control characters in multipart {field_name}"
        )));
    }
    Ok(())
}

pub fn build_multipart_body(boundary: &str, fields: &[MultipartField]) -> Result<Vec<u8>> {
    validate_header_token(boundary, "boundary")?;

    let mut buf = Vec::new();
    for field in fields {
        validate_header_token(&field.name, "name")?;
        if let Some(filename) = &field.filename {
            validate_header_token(filename, "filename")?;
        }
        if let Some(ct) = &field.content_type {
            validate_header_token(ct, "content_type")?;
        }

        buf.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        match &field.filename {
            Some(filename) => {
                buf.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n",
                        name = field.name,
                        filename = filename
                    )
                    .as_bytes(),
                );
            }
            None => {
                buf.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{name}\"\r\n",
                        name = field.name
                    )
                    .as_bytes(),
                );
            }
        }
        if let Some(ct) = &field.content_type {
            buf.extend_from_slice(format!("Content-Type: {ct}\r\n").as_bytes());
        }
        buf.extend_from_slice(b"\r\n");
        buf.extend_from_slice(&field.data);
        buf.extend_from_slice(b"\r\n");
    }
    buf.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    Ok(buf)
}

pub fn build_multipart_request(
    uri: &str,
    method: Method,
    mut headers: Option<HeaderMap>,
    query: Option<Value>,
    fields: &[MultipartField],
) -> Result<Request<Vec<u8>>> {
    let mut req_url = Url::parse(uri)?;
    append_query_params(&mut req_url, query.as_ref());

    let boundary = next_boundary();
    let body = build_multipart_body(&boundary, fields)?;

    let mut builder = Request::builder().method(method).uri(req_url.as_str());
    let ct_header = HeaderValue::from_str(&format!("multipart/form-data; boundary={boundary}"))
        .map_err(|e| Error::InternalServer(e.to_string()))?;

    if let Some(h) = headers.take()
        && let Some(target_headers) = builder.headers_mut()
    {
        target_headers.extend(h);
    }
    if let Some(target_headers) = builder.headers_mut() {
        target_headers.insert(http::header::CONTENT_TYPE, ct_header);
    }

    Ok(builder.body(body)?)
}

pub fn parse_url(uri: &str) -> Result<Url> {
    Ok(Url::parse(uri)?)
}

pub fn parse_query(uri: &str) -> Result<HashMap<String, String>> {
    let parsed = Url::parse(uri)?;
    Ok(parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect())
}

pub struct RequestBuilder {
    uri: String,
    method: Method,
    headers: Option<HeaderMap>,
    query: Option<Value>,
    body: Option<Value>,
}

impl RequestBuilder {
    pub fn new(uri: impl Into<String>) -> Self {
        Self {
            uri: uri.into(),
            method: Method::POST,
            headers: None,
            query: None,
            body: None,
        }
    }

    pub fn method(mut self, method: Method) -> Self {
        self.method = method;
        self
    }

    pub fn headers(mut self, headers: HeaderMap) -> Self {
        self.headers = Some(headers);
        self
    }

    pub fn query(mut self, query: Value) -> Self {
        self.query = Some(query);
        self
    }

    pub fn body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    pub fn build(self) -> Result<Request<Vec<u8>>> {
        build_request(&self.uri, self.method, self.headers, self.query, self.body)
    }
}

#[derive(Debug)]
pub(crate) enum MpResponse<T> {
    Success(T),
    Error {
        raw_code: i64,
        code: Option<ErrorCode>,
        message: String,
    },
}

impl<'de, T> Deserialize<'de> for MpResponse<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;

        if let Some(obj) = value.as_object()
            && let Some(errcode_val) = obj.get("errcode")
        {
            let raw_code = errcode_val
                .as_i64()
                .ok_or_else(|| de::Error::custom("invalid errcode type, expected integer"))?;

            if raw_code != 0 {
                let message = obj
                    .get("errmsg")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let code = i32::try_from(raw_code)
                    .ok()
                    .and_then(|c| ErrorCode::deserialize(Value::from(c)).ok());

                return Ok(MpResponse::Error {
                    raw_code,
                    code,
                    message,
                });
            }
        }

        let data = T::deserialize(value).map_err(de::Error::custom)?;
        Ok(MpResponse::Success(data))
    }
}

impl<T> MpResponse<T> {
    pub(crate) fn extract(self) -> Result<T> {
        match self {
            Self::Success(data) => Ok(data),
            Self::Error {
                raw_code,
                code,
                message,
            } => {
                log_error!(
                    "微信返回错误: errcode={}, known_code={:?}, errmsg={}",
                    raw_code,
                    code,
                    message
                );
                match code {
                    Some(known) => Err((known, message).into()),
                    None => Err(Error::InternalServer(format!(
                        "wechat api error (errcode={raw_code}): {message}"
                    ))),
                }
            }
        }
    }
}

pub trait ResponseExt {
    fn ensure_success(&self) -> Result<()>;
    fn to_raw(self) -> Result<Vec<u8>>;
    fn into_bytes(self) -> Vec<u8>;
    fn to_json<T: DeserializeOwned + fmt::Debug>(self) -> Result<T>;
}

impl ResponseExt for Response<Vec<u8>> {
    fn ensure_success(&self) -> Result<()> {
        let status = self.status();
        if status.is_success() {
            Ok(())
        } else {
            let preview = String::from_utf8_lossy(self.body());
            let snippet: String = preview.chars().take(256).collect();
            Err(Error::InternalServer(format!(
                "unexpected http status {status}: {snippet}"
            )))
        }
    }

    fn to_raw(self) -> Result<Vec<u8>> {
        if self.status().is_success() {
            Ok(self.into_body())
        } else {
            let (_parts, body) = self.into_parts();
            let message = String::from_utf8_lossy(&body.to_vec()).to_string();
            Err(Error::InternalServer(message))
        }
    }

    fn into_bytes(self) -> Vec<u8> {
        self.into_body()
    }

    fn to_json<T: DeserializeOwned + fmt::Debug>(self) -> Result<T> {
        self.ensure_success()?;
        if self.body().is_empty() {
            return Err(Error::InternalServer("empty response body".to_string()));
        }
        let parsed: MpResponse<T> = serde_json::from_slice(self.body())?;
        parsed.extract()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::StatusCode;
    use serde_json::json;

    #[test]
    fn test_build_request_query_params_and_default_content_type() {
        let req = build_request(
            "https://example.com/api",
            Method::POST,
            None,
            Some(json!({
                "appid": "wx123456",
                "page": 2,
                "force": true,
                "ignored": null,
                "nested": {"a": 1}
            })),
            Some(json!({"hello": "world"})),
        )
        .expect("build_request should succeed");

        assert_eq!(
            req.headers().get(http::header::CONTENT_TYPE).unwrap(),
            "application/json; charset=utf-8"
        );

        let parsed = Url::parse(&req.uri().to_string()).expect("valid uri");
        let pairs: Vec<(String, String)> = parsed
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();

        assert!(pairs.contains(&("appid".to_string(), "wx123456".to_string())));
        assert!(pairs.contains(&("page".to_string(), "2".to_string())));
        assert!(pairs.contains(&("force".to_string(), "true".to_string())));
        assert!(pairs.contains(&("nested".to_string(), r#"{"a":1}"#.to_string())));
        assert!(!pairs.iter().any(|(k, _)| k == "ignored"));
    }

    #[test]
    fn test_multipart_validation_rejects_crlf() {
        let fields = vec![MultipartField {
            name: "file\r\nInjected: bad".to_string(),
            filename: Some("test.txt".to_string()),
            content_type: Some("text/plain".to_string()),
            data: b"abc".to_vec(),
        }];
        let err = build_multipart_body("----Boundary123", &fields).unwrap_err();
        assert!(matches!(err, Error::InvalidParameter(_)));
    }

    #[test]
    fn test_response_ext_checks_http_status_and_empty_body() {
        let err_res = Response::builder()
            .status(StatusCode::BAD_GATEWAY)
            .body(b"bad gateway".to_vec())
            .unwrap();
        assert!(err_res.to_json::<serde_json::Value>().is_err());

        let empty_res = Response::builder()
            .status(StatusCode::OK)
            .body(Vec::new())
            .unwrap();
        assert!(empty_res.to_json::<serde_json::Value>().is_err());
    }
}
