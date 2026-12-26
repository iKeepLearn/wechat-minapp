# wechat-minapp

[![WeChat](https://img.shields.io/badge/WeChat-07C160?style=for-the-badge&logo=wechat&logoColor=white)](https://github.com/ikeeplearn/wechat-minapp)

微信小程序和服务号服务端 API SDK。

## 项目结构

本项目已拆分为多个 crate，便于按需使用：

```
wechat-minapp/
├── wechat-core/      # 核心功能（AccessToken, HTTP 客户端）
├── wechat-minapp/    # 小程序 API
└── wechatmp/         # 服务号 API
```

### Crates

- **[wechat-core](./crates/wechat-core)** - 核心功能库，提供访问令牌管理和 HTTP 客户端抽象
- **[wechat-minapp](./crates/wechat-minapp)** - 小程序服务端 API
- **[wechatmp](./crates/wechatmp)** - 服务号服务端 API

## 功能

### wechat-minapp（小程序）

- **访问令牌**：普通版 / 稳定版 `access_token` 获取、缓存与自动刷新
- **小程序登录**：登录凭证校验、登录态检验与重置
- **用户信息**：获取手机号、检查加密信息、支付后获取 UnionID、获取插件用户 openpid、获取用户 encryptKey
- **小程序码与链接**：小程序码、不限制的小程序码、小程序二维码、ShortLink、URL Scheme、NFC Scheme、URL Link
- **内容安全**：文本内容安全检测、多媒体内容安全识别、用户安全等级评估
- **消息相关**：发送订阅消息、订阅消息模板管理、动态消息、服务卡片

### wechatmp（服务号）

- 获取访问令牌
- 模板消息与一次性订阅消息
- 订阅通知
- 群发消息
- 自动回复规则
- 用户管理（标签、用户信息、黑名单）
- 二维码与短链
- 自定义菜单
- 素材管理

## 快速开始

### 使用小程序功能

```toml
[dependencies]
wechat-minapp = "4.2"
```

```rust
use wechat_minapp::user::User;
use wechat_minapp::WechatMinapp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMinapp::new("your_app_id", "your_app_secret");

    let token = client.token().await?;
    println!("Access Token: {}", token);

    let user = User::new(client);
    let credential = user.login("wx_login_code").await?;
    println!("OpenID: {}", credential.open_id());

    Ok(())
}
```

### 使用服务号功能

```toml
[dependencies]
wechatmp = "2.1"
```

```rust
use wechatmp::WechatMp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let token = client.token().await?;
    println!("Access Token: {}", token);
    Ok(())
}
```

## 详细文档

各 crate 的详细文档请参考对应目录下的 README：

- [wechat-core 文档](./crates/wechat-core/README.md)
- [wechat-minapp 文档](./crates/wechat-minapp/README.md)
- [wechatmp 文档](./crates/wechatmp/README.md)

## 许可证

MIT
