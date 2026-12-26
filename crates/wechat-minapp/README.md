# wechat-minapp

微信小程序服务端 API SDK

[![WeChat](https://img.shields.io/badge/WeChat-07C160?style=for-the-badge&logo=wechat&logoColor=white)](https://github.com/ikeeplearn/wechat-minapp)

## 功能

- **访问令牌**：普通版与稳定版 `access_token` 获取、缓存与自动刷新
- **小程序登录**：登录凭证校验（`code2Session`）、登录态检验与重置
- **用户信息**：获取手机号、检查加密信息、支付后获取 UnionID、获取插件用户 openpid、获取用户 encryptKey
- **小程序码与小程序链接**：小程序码、不限制的小程序码、小程序二维码、ShortLink、URL Scheme、NFC Scheme、URL Link
- **内容安全**：文本内容安全检测、多媒体内容安全识别、用户安全等级评估
- **消息相关**：发送订阅消息、订阅消息模板管理、动态消息、服务卡片
- **参数校验**：使用 newtype 与 Builder 对页面路径、query、场景值等参数进行校验

## 快速开始

```toml
[dependencies]
wechat-minapp = "4.2"
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化客户端
    let client = WechatMinapp::new("your_app_id", "your_app_secret");

    // 获取 access_token
    let token = client.token().await?;
    println!("Access Token: {}", token);

    // 用户登录
    let user = User::new(client);
    let credential = user.login("wx_login_code").await?;
    println!("OpenID: {}", credential.open_id());

    Ok(())
}
```

## 小程序登录

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

async fn login_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);

    let credential = user.login("wx_login_code").await?;
    println!("openid: {}", credential.open_id());
    println!("unionid: {:?}", credential.union_id());

    // 检查登录态
    user.check_session_key(credential.session_key(), credential.open_id())
        .await?;

    // 重置登录态
    let new_credential = user
        .reset_session_key(credential.session_key(), credential.open_id())
        .await?;
    println!("new openid: {}", new_credential.open_id());

    Ok(())
}
```

## 用户信息

### 解析加密用户信息

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

async fn decrypt_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);
    let credential = user.login("wx_login_code").await?;

    let info = credential.decrypt("encrypted_data", "iv")?;
    println!("昵称: {}", info.nickname());
    println!("地区: {}-{}-{}", info.country(), info.province(), info.city());
    println!("头像: {}", info.avatar());

    Ok(())
}
```

### 获取手机号

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

async fn phone_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);

    // 第二个参数为可选 openid
    let contact = user.get_contact("phone_code", None).await?;
    println!("手机号: {}", contact.phone_number());
    println!("纯手机号: {}", contact.pure_phone_number());

    Ok(())
}
```

### 检查加密信息

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

async fn check_encrypted_data_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);

    let result = user.check_encrypted_data("encrypted_msg_hash").await?;
    println!("是否合法: {}", result.valid());

    Ok(())
}
```

### 支付后获取 UnionID

```rust
use wechat_minapp::user::{GetPaidUnionidArgs, User};
use wechat_minapp::WechatMinapp;

async fn paid_unionid_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);

    // transaction_id 与 mch_id + out_trade_no 二选一
    let args = GetPaidUnionidArgs::builder()
        .openid("user_openid")
        .transaction_id("wx_transaction_id")
        .build()?;
    let result = user.get_paid_unionid(args).await?;
    println!("unionid: {:?}", result.unionid());

    Ok(())
}
```

### 获取插件用户 openpid

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

async fn plugin_openpid_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);

    let result = user.get_plugin_open_pid("plugin_login_code").await?;
    println!("openpid: {}", result.openpid());

    Ok(())
}
```

### 获取用户 encryptKey

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

async fn encrypt_key_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let user = User::new(client);
    let credential = user.login("wx_login_code").await?;

    let result = user
        .get_user_encrypt_key(credential.session_key(), credential.open_id())
        .await?;
    for key in &result.key_info_list {
        println!("version: {}, iv: {}", key.version, key.iv);
    }

    Ok(())
}
```

## 小程序码与小程序链接

### 生成小程序码

```rust
use wechat_minapp::qr::{Qr, QrCodeArgs};
use wechat_minapp::WechatMinapp;

async fn qr_code_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let qr = Qr::new(client);

    let args = QrCodeArgs::builder()
        .path("pages/index/index")
        .width(300)
        .build()?;
    let qr_code = qr.qr_code(args).await?;
    let buffer = qr_code.buffer();

    std::fs::write("qrcode.png", buffer)?;
    Ok(())
}
```

### 生成不限制的小程序码

```rust
use wechat_minapp::qr::{Qr, UnlimitedQrCodeArgs};
use wechat_minapp::WechatMinapp;

async fn unlimited_qr_code_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let qr = Qr::new(client);

    let args = UnlimitedQrCodeArgs::builder()
        .page("pages/index/index")
        .scene("id=123")
        .width(300)
        .build()?;
    let qr_code = qr.unlimited_qr_code(args).await?;

    Ok(())
}
```

### 生成小程序二维码

```rust
use wechat_minapp::qr::{CreateQrCodeArgs, Qr};
use wechat_minapp::WechatMinapp;

async fn create_qr_code_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let qr = Qr::new(client);

    let args = CreateQrCodeArgs::builder()
        .path("pages/index/index")
        .width(280)
        .build()?;
    let qr_code = qr.create_qr_code(args).await?;

    Ok(())
}
```

### 生成 ShortLink

```rust
use wechat_minapp::link::{Link, ShortLinkArgs};
use wechat_minapp::WechatMinapp;

async fn short_link_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let link = Link::new(client);

    let args = ShortLinkArgs::builder()
        .path("https://example.com/pages/item?id=123")
        .page_title("商品详情")
        .with_permanent()
        .build()?;
    let short_link = link.short_link(args).await?;
    println!("short link: {}", short_link.link());

    Ok(())
}
```

### 生成与查询 URL Scheme

```rust
use wechat_minapp::link::{ExpireType, GenerateSchemeArgs, Link, QuerySchemeArgs, QueryType};
use wechat_minapp::qr::MinappEnvVersion;
use wechat_minapp::WechatMinapp;

async fn scheme_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let link = Link::new(client);

    let args = GenerateSchemeArgs::builder()
        .path("pages/index/index")
        .query("id=123")
        .env_version(MinappEnvVersion::Release)
        .expire_type(ExpireType::ExpireInterval)
        .expire_interval(7)
        .build()?;
    let result = link.generate_scheme(args).await?;
    println!("openlink: {}", result.openlink());

    let args = QuerySchemeArgs::builder()
        .scheme(result.openlink())
        .query_type(QueryType::Info)
        .build()?;
    let info = link.query_scheme(args).await?;
    println!("scheme info: {:?}", info.scheme_info);

    Ok(())
}
```

### 生成 NFC Scheme

```rust
use wechat_minapp::link::{GenerateNfcSchemeArgs, Link};
use wechat_minapp::WechatMinapp;

async fn nfc_scheme_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let link = Link::new(client);

    let args = GenerateNfcSchemeArgs::builder()
        .path("pages/index/index")
        .query("id=123")
        .model_id("your_model_id")
        .build()?;
    let result = link.generate_nfc_scheme(args).await?;
    println!("openlink: {}", result.openlink());

    Ok(())
}
```

### 生成与查询加密 URL Link

```rust
use wechat_minapp::link::{ExpireType, GenerateUrlLinkArgs, Link, QueryUrlLinkArgs, QueryType};
use wechat_minapp::WechatMinapp;

async fn url_link_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let link = Link::new(client);

    let args = GenerateUrlLinkArgs::builder()
        .path("pages/index/index")
        .query("id=123")
        .expire_type(ExpireType::ExpireInterval)
        .expire_interval(7)
        .build()?;
    let result = link.generate_url_link(args).await?;
    println!("url link: {}", result.url_link());

    let args = QueryUrlLinkArgs::builder()
        .url_link(result.url_link())
        .query_type(QueryType::Info)
        .build()?;
    let info = link.query_url_link(args).await?;
    println!("url link info: {:?}", info.url_link_info);

    Ok(())
}
```

## 内容安全

### 文本内容安全检测

```rust
use wechat_minapp::minapp_security::{Args, MinappSecurity, Scene};
use wechat_minapp::WechatMinapp;

async fn msg_sec_check_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let security = MinappSecurity::new(client);

    let args = Args::builder()
        .content("需要检测的文本内容")
        .scene(Scene::Comment)
        .openid("user_openid")
        .build()?;
    let result = security.msg_sec_check(&args).await?;

    if result.is_pass() {
        println!("内容安全，可以发布");
    } else if result.needs_review() {
        println!("内容需要人工审核");
    } else {
        println!("内容有风险，建议修改");
    }

    Ok(())
}
```

### 多媒体内容安全识别（异步）

```rust
use wechat_minapp::minapp_security::{MediaCheckType, MediaSecCheckArgs, MinappSecurity, Scene};
use wechat_minapp::WechatMinapp;

async fn media_check_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let security = MinappSecurity::new(client);

    let args = MediaSecCheckArgs::builder()
        .media_url("https://example.com/image.jpg")
        .media_type(MediaCheckType::Image)
        .scene(Scene::Profile)
        .openid("user_openid")
        .build()?;
    let result = security.media_check_async(&args).await?;
    println!("trace_id: {:?}", result.trace_id);

    Ok(())
}
```

### 获取用户安全等级

```rust
use wechat_minapp::minapp_security::{MinappSecurity, RiskScene, UserRiskRankArgs};
use wechat_minapp::WechatMinapp;

async fn user_risk_rank_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let security = MinappSecurity::new(client);

    let args = UserRiskRankArgs::builder()
        .openid("user_openid")
        .scene(RiskScene::Register)
        .client_ip("192.168.1.1")
        .build()?;
    let result = security.get_user_risk_rank(&args).await?;
    println!("风险等级: {:?}", result.risk_rank);

    Ok(())
}
```

## 消息相关

### 发送订阅消息

```rust
use serde_json::json;
use wechat_minapp::template_message::{SendMessageArgs, TemplateMessage};
use wechat_minapp::WechatMinapp;

async fn send_message_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let template = TemplateMessage::new(client);

    let args = SendMessageArgs::builder()
        .touser("user_openid")
        .template_id("template_id")
        .page("pages/index/index")
        .data(json!({
            "thing1": {"value": "订单支付成功"},
            "amount2": {"value": "¥99.00"}
        }))
        .miniprogram_state("formal")
        .lang("zh_CN")
        .build()?;
    let result = template.send_message(args).await?;
    println!("msgid: {:?}", result.msgid);

    Ok(())
}
```

### 订阅消息模板管理

支持：`get_category()`、`get_pub_template_titles()`、`get_pub_template_keywords()`、`add_template()`、`get_templates()`、`delete_template()`。

```rust
use wechat_minapp::template_message::{AddTemplateArgs, GetPubTemplateTitlesArgs, TemplateMessage};
use wechat_minapp::WechatMinapp;

async fn template_management_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let template = TemplateMessage::new(client);

    let categories = template.get_category().await?;
    let args = GetPubTemplateTitlesArgs::builder()
        .ids("1,2")
        .start(0)
        .limit(10)
        .build()?;
    let titles = template.get_pub_template_titles(args).await?;
    println!("categories: {}, titles: {}", categories.data.len(), titles.count);

    let args = AddTemplateArgs::builder()
        .tid("template_title_id")
        .kid_list([1, 2])
        .scene_desc("订单通知")
        .build()?;
    let selected = template.add_template(args).await?;
    println!("pri_tmpl_id: {}", selected.pri_tmpl_id());

    template.delete_template(selected.pri_tmpl_id()).await?;

    Ok(())
}
```

### 动态消息

支持：`create_activity_id()`、`set_updatable_msg()`、`set_chat_tool_msg()`。

```rust
use wechat_minapp::template_message::{CreateActivityIdArgs, SetUpdatableMsgArgs, TargetState, TemplateMessage};
use wechat_minapp::WechatMinapp;

async fn updatable_message_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let template = TemplateMessage::new(client);

    let args = CreateActivityIdArgs::builder()
        .openid("user_openid")
        .build()?;
    let activity = template.create_activity_id(args).await?;

    let args = SetUpdatableMsgArgs::builder()
        .activity_id(activity.activity_id.clone())
        .target_state(TargetState::Started)
        .parameter("member_count", "1")
        .build()?;
    template.set_updatable_msg(args).await?;

    Ok(())
}
```

### 服务卡片

支持：`set_user_notify()`、`set_user_notify_ext()`、`get_user_notify()`。

```rust
use wechat_minapp::template_message::{SetUserNotifyArgs, TemplateMessage};
use wechat_minapp::WechatMinapp;

async fn service_card_example() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");
    let template = TemplateMessage::new(client);

    let args = SetUserNotifyArgs::builder()
        .openid("user_openid")
        .notify_type(1)
        .notify_code("notify_code")
        .content_json(r#"{"key":"value"}"#)
        .build()?;
    template.set_user_notify(args).await?;

    Ok(())
}
```

## 相关 Crates

- [wechat-core](https://crates.io/crates/wechat-core) - 核心功能库
- [wechatmp](https://crates.io/crates/wechatmp) - 服务号服务端 API

## 许可证

MIT
