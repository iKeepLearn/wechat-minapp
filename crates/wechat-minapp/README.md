# wechat-minapp

微信小程序服务端API SDK

[![WeChat](https://img.shields.io/badge/WeChat-07C160?style=for-the-badge&logo=wechat&logoColor=white)](https://github.com/ikeeplearn/wechat-minapp)

## 功能

- 获取访问令牌
- 用户登录凭证校验
- 解析用户信息
- 获取用户手机号
- 生成小程序码
- 内容安全检测（文本 + 多媒体图片/音频）
- 用户安全等级评估
- 生成小程序链接
- 发送小程序模板消息

## 快速开始

```rust
use wechat_minapp::WechatMinapp;
use wechat_minapp::user::User;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化客户端
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    
    // 获取 access_token
    let token = client.token().await?;
    println!("Access Token: {}", token);
    
    // 用户登录
    let user = User::new(client);
    let credential = user.login("code").await?;
    println!("OpenID: {}", credential.open_id());
    
    Ok(())
}
```

### 获取 access token

```rust
use  wechat_minapp::{WechatMinapp, 
NormalToken, MemoryTokenStorage, ReqwestHttpClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_id = "your app id";
    let app_secret = "your app secret";
    let http_client = Arc::new(ReqwestHttpClient::new());
    let token_type = Arc::new(NormalToken::new(
        &app_id,
        &secret,
        http_client.clone(),
    ));
    let token_storage = Arc::new(MemoryTokenStorage::new(token_type));
    let client =  WechatMinapp::custom(http_client, token_storage)

    let access_token = client.token().await?;

    Ok(())
}
```

### 获取 stable access token

```rust
use wechat_minapp::WechatMinapp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_id = "your app id";
    let app_secret = "your app secret";

    let client = WechatMinapp::new(app_id, app_secret);
    let access_token = client.token().await?;

    Ok(())
}
```

### 生成小程序码

```rust
use wechat_minapp::WechatMinapp;
use wechat_minapp::qr::{Qr, QrCodeArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let qr = Qr::new(client);
    
    let args = QrCodeArgs::builder()
        .path("pages/index/index")
        .width(300)
        .build()?;
    
    let qr_code = qr.qr_code(args).await?;
    let buffer = qr_code.buffer();
    
    Ok(())
}
```


### 登录

```rust
use wechat_minapp::WechatMinapp;
use wechat_minapp::user::{User, Contact};
use serde::Deserialize;

use crate::{Error, state::AppState};
use actix_web::{Responder, web};

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Logger {
   pub code: String,
}

pub async fn login(
    state: web::Data<AppState>,
    logger: web::Json<Logger>,
) -> Result<impl Responder, Error> {
    let user = User::new(state.client);
    let credential = user.login(&logger.code).await?;

    Ok(())
}
```

### 解码用户信息

```rust
use wechat_minapp::WechatMinapp;
use wechat_minapp::user::{User, Contact};
use serde::Deserialize;

use crate::{Error, state::AppState};
use actix_web::{Responder, web};

#[derive(Deserialize, Default)]
pub struct EncryptedPayload {
   pub code: String,
   pub encrypted_data: String,
   pub iv: String,
}

pub async fn user_info(
    state: web::Data<AppState>,
    payload: web::Json<EncryptedPayload>,
) -> Result<impl Responder, Error> {
    let client = state.wechat_minapp.client();
    let user = User::new(client);
    let credential = user.login(&payload.code).await?;
    let user_info = credential.decrypt(&payload.encrypted_data, &payload.iv)?;

    Ok(web::Json(user_info))
}

```

### 获取用户手机号

```rust
use wechat_minapp::WechatMinapp;
use wechat_minapp::user::User;
use serde::Deserialize;

use crate::{Error, state::AppState};
use actix_web::{Responder, web};

#[derive(Deserialize, Default)]
pub struct PhonePayload {
   pub code: String,
   pub openid: Option<String>,
}

pub async fn get_phone_num(
    state: web::Data<AppState>,
    payload: web::Json<PhonePayload>,
) -> Result<impl Responder, Error> {
     let user = User::new(state.client);
     let phone = user.get_contact(&payload.code,&payload.openid).await?;

    Ok(web::Json(phone))
}

```

### 生成小程序码

```rust
use wechat_minapp::WechatMinapp;
use wechat_minapp::qr::{QrCodeArgs,Qr, MinappEnvVersion};
use serde::Deserialize;

use crate::{Error, state::AppState};
use actix_web::{Responder, web};


pub async fn get_user_qr(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
) -> Result<impl Responder, Error> {

    let page:&str = "/index";
    let qr_args = QrCodeArgs::builder().path(&page).build()?;
    let qr = Qr::new(state.client);
    let buffer = qr.qr_code(qr_args).await?;

    Ok(buffer)
}

```


### 检查文本内容安全

```rust
use wechat_minapp::minapp_security::{Args, Scene,MinappSecurity};
use wechat_minapp::WechatMinapp;
use crate::{Error, state::AppState};
use actix_web::{Responder, web};
use serde::{Deserialize,Serialize};

#[derive(Deserialize,Serialize)]
pub struct ContentCheck {
   pub content: String,
   pub scene: Scene,
}

pub async fn check_content(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
    data: web::Json<ContentCheck>
) -> Result<impl Responder, Error> {

let args = Args::builder()
        .content(&data.content)
        .scene(data.scene)
        .openid(user.openid)
        .build()?;
    let security = MinappSecurity::new(state.client);
    let result = security.msg_sec_check(&args).await?;
    
    if result.is_pass() {
        println!("内容安全，可以发布");
    } else if result.needs_review() {
        println!("内容需要人工审核");
    } else {
        println!("内容有风险，建议修改");
    }
    
    Ok(web::Json(result))
}

```

### 检查多媒体内容安全（图片/音频异步检测）

```rust
use wechat_minapp::minapp_security::{MediaSecCheckArgs, MediaCheckType, Scene, MinappSecurity};
use wechat_minapp::WechatMinapp;
use crate::{Error, state::AppState};
use actix_web::{Responder, web};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct MediaCheckReq {
    pub media_url: String,
    pub media_type: MediaCheckType,
    pub scene: Scene,
}

pub async fn check_media(
    user: AuthenticatedUser,
    state: web::Data<AppState>,
    data: web::Json<MediaCheckReq>
) -> Result<impl Responder, Error> {
    let args = MediaSecCheckArgs::builder()
        .media_url(&data.media_url)
        .media_type(data.media_type)
        .scene(data.scene)
        .openid(&user.openid)
        .build()?;

    let security = MinappSecurity::new(state.client);
    let result = security.media_check_async(&args).await?;

    // 异步检测，保存 trace_id 用于匹配后续推送结果
    Ok(web::Json(serde_json::json!({
        "trace_id": result.trace_id
    })))
}

```

### 获取用户安全等级

```rust
use wechat_minapp::minapp_security::{UserRiskRankArgs, RiskScene, MinappSecurity};
use wechat_minapp::WechatMinapp;
use crate::{Error, state::AppState};
use actix_web::{Responder, web};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct RiskRankReq {
    pub openid: String,
    pub scene: RiskScene,
}

pub async fn get_risk_rank(
    state: web::Data<AppState>,
    data: web::Json<RiskRankReq>,
    client_ip: String,
) -> Result<impl Responder, Error> {
    let args = UserRiskRankArgs::builder()
        .openid(&data.openid)
        .scene(data.scene)
        .client_ip(&client_ip)
        .build()?;

    let security = MinappSecurity::new(state.client);
    let result = security.get_user_risk_rank(&args).await?;

    if result.is_high_risk() {
        println!("高风险用户，需加强验证");
    }

    Ok(web::Json(result))
}

```


### 生成电商短链接

```rust
use wechat_minapp::link::{Link, ShortLinkArgs};
use wechat_minapp::WechatMinapp;
use crate::{Error, state::AppState};
use actix_web::{Responder, web};
use serde::{Deserialize,Serialize};

#[derive(Deserialize,Serialize)]
pub struct ShortLinkDto {
   pub page_url: String,
   pub page_title: Option<String>,
   pub is_permanent:Option<bool>
}

pub async fn get_user_qr(
    state: web::Data<AppState>,
    date:web::Json<ShortLinkDto>
) -> Result<impl Responder, Error> {

    let mut args = ShortLinkArgs::builder().path(date.page_url);
    
    if let Some(page_title)=data.page_title{
      args = args.page_title(page_title);
    }
    
    if let Some(is_permanent)=data.is_permanent{
      args = args.with_permanent(is_permanent);
    }
   
    
    let args = args.build()?;

    let link = Link::new(state.client);
    let result = lik.short_link(args).await?;
    
    Ok(web::Json(result))
}

```

## 相关 Crates

- [wechat-core](https://crates.io/crates/wechat-core) - 核心功能库
- [wechatmp](https://crates.io/crates/wechatmp) - 服务号服务端 API

## 许可证

MIT
