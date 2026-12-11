# wechat-mp

微信服务号服务端 API SDK

[![WeChat](https://img.shields.io/badge/WeChat-07C160?style=for-the-badge&logo=wechat&logoColor=white)](https://github.com/ikeeplearn/wechat-minapp)

## 功能

- **Access Token** - 获取访问令牌
- **模板消息** - 发送模板消息、一次性订阅消息、行业管理、模板列表、拦截查询
- **订阅通知** - 发送订阅通知、模板选用/删除/列表/关键词/类目查询
- **群发消息** - 按标签/OpenID 群发、删除、状态查询、速度控制、素材上传、预览
- **自动回复** - 获取自动回复规则
- **用户管理** - 标签管理、用户信息、关注列表、黑名单、openid 转换
- **二维码与短链** - 生成二维码、二维码跳转规则管理、长链短链互转
- **自定义菜单** - 默认菜单创建/删除/查询、个性化菜单管理
- **素材管理** - 临时/永久素材获取、删除、列表、总数统计

## 快速开始

```rust
use wechat_mp::WechatMp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化客户端
    let client = WechatMp::new("your_app_id", "your_app_secret");
    
    // 获取 access_token
    let token = client.token().await?;
    println!("Access Token: {}", token);
    
    Ok(())
}
```

## 使用示例

### 发送模板消息

```rust
use wechat_mp::WechatMp;
use wechat_mp::mp_message::{TemplateMessage, SendMessageArgs};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let template = TemplateMessage::new(client);

    let data = json!({
        "thing1": {"value": "订单支付成功"},
        "amount2": {"value": "¥99.00"},
    });

    let args = SendMessageArgs::builder()
        .touser("openid")
        .template_id("template_id")
        .data(data)
        .build()?;

    let result = template.send_message(args).await?;

    Ok(())
}
```

### 一次性订阅消息 & 行业管理

```rust
use wechat_mp::WechatMp;
use wechat_mp::mp_message::{TemplateMessage, TemplateSubscribeArgs, SetIndustryArgs, SubscribeMiniprogram};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let tmpl = TemplateMessage::new(client);

    // 获取行业信息
    let industry = tmpl.get_industry().await?;

    // 设置所属行业
    tmpl.set_industry(SetIndustryArgs {
        industry_id1: "1".into(),
        industry_id2: "4".into(),
    }).await?;

    // 获取已选用模板列表
    let templates = tmpl.get_all_templates().await?;

    // 发送一次性订阅消息
    let args = TemplateSubscribeArgs {
        touser: "openid".into(),
        template_id: "template_id".into(),
        url: None,
        miniprogram: Some(SubscribeMiniprogram {
            appid: "appid".into(),
            pagepath: "index?foo=bar".into(),
        }),
        scene: "1000".into(),
        title: "订阅通知".into(),
        data: json!({"content": {"value": "您好！", "color": "#FF0000"}}),
    };
    tmpl.template_subscribe(args).await?;

    Ok(())
}
```

### 发送订阅通知 & 模板管理

```rust
use wechat_mp::WechatMp;
use wechat_mp::mp_message::{SubscribeNotify, SendNewSubscribeMsgArgs, AddTemplateArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let notify = SubscribeNotify::new(client);

    // 获取类目
    let categories = notify.get_category().await?;

    // 获取类目下的公共模板
    let titles = notify.get_pub_template_titles("123,456", 0, 20).await?;

    // 获取模板关键词
    let keywords = notify.get_template_keywords("tid").await?;

    // 选用模板
    let result = notify.add_template(AddTemplateArgs {
        tid: "tid".into(),
        kid_list: vec![3, 5, 4],
        scene_desc: "订单通知".into(),
    }).await?;

    // 发送订阅通知
    notify.send(SendNewSubscribeMsgArgs {
        touser: "openid".into(),
        template_id: "template_id".into(),
        page: Some("index?foo=bar".into()),
        data: serde_json::json!({
            "phrase3": {"value": "审核通过"},
            "name1": {"value": "订阅"},
        }),
        miniprogram_state: "formal".into(),
        lang: "zh_CN".into(),
    }).await?;

    Ok(())
}
```

### 群发消息

```rust
use wechat_mp::WechatMp;
use wechat_mp::mp_message::{MassMessage, Article, UploadNewsMsgArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let mass = MassMessage::new(client);

    // 上传图文消息素材
    let upload = mass.upload_news(UploadNewsMsgArgs {
        articles: vec![Article {
            title: "标题".into(),
            thumb_media_id: "media_id".into(),
            content: "<p>内容</p>".into(),
            author: Some("作者".into()),
            content_source_url: Some("https://example.com".into()),
            digest: None,
            show_cover_pic: Some(1),
            need_open_comment: Some(1),
            only_fans_can_comment: Some(0),
        }],
    }).await?;

    // 根据标签群发
    mass.send_all(serde_json::json!({
        "filter": {"is_to_all": true},
        "msgtype": "text",
        "text": {"content": "群发消息"},
        "clientmsgid": "unique_id"
    })).await?;

    // 查询发送状态
    let status = mass.get_status(wechat_mp::mp_message::MassMsgGetArgs {
        msg_id: "msg_id".into(),
    }).await?;

    Ok(())
}
```

### 获取自动回复规则

```rust
use wechat_mp::WechatMp;
use wechat_mp::mp_message::AutoReply;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let autoreply = AutoReply::new(client);

    let info = autoreply.get_current_autoreply_info().await?;

    Ok(())
}
```

### 用户管理

```rust
use wechat_mp::WechatMp;
use wechat_mp::user::{User, TagCreateArgs, UserInfoArgs, UserRemarkArgs, BatchTagArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let user = User::new(client);

    // 创建标签
    let tag = user.create_tag(TagCreateArgs::new("会员用户")).await?;
    println!("创建标签: {:?}", tag.tag.name);

    // 获取所有标签
    let tags = user.get_tags().await?;
    println!("标签总数: {}", tags.tags.len());

    // 获取用户信息
    let info = user.get_user_info(UserInfoArgs::new("openid")).await?;
    println!("关注状态: {:?}", info.subscribe);

    // 设置备注名
    user.update_remark(UserRemarkArgs::new("openid", "张三")).await?;

    // 批量打标签
    user.batch_tag(BatchTagArgs::new(1, vec!["openid1".into(), "openid2".into()])).await?;

    // 获取关注用户列表
    let followers = user.get_followers(None).await?;
    println!("关注总数: {}", followers.total);

    // 拉黑用户
    user.batch_blacklist(wechat_mp::user::OpenidListArgs::new(vec!["bad_user".into()])).await?;

    Ok(())
}
```

### 二维码与短链

```rust
use wechat_mp::WechatMp;
use wechat_mp::qrcode::{QrCode, QrCodeCreateArgs, ShortenGenArgs, QrJumpAddArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let qr = QrCode::new(client);

    // 生成临时整型场景二维码
    let temp_qr = qr.create(QrCodeCreateArgs::temporary_scene(123, 604800)).await?;
    println!("QR ticket: {}", temp_qr.ticket);
    println!("QR image URL: {}", temp_qr.qr_image_url());

    // 生成永久字符串场景二维码
    let perm_qr = qr.create(QrCodeCreateArgs::permanent_str_scene("scene_value")).await?;

    // 长链转短链
    let short = qr.gen_short_key(ShortenGenArgs::new("some long data")).await?;
    println!("Short key: {:?}", short.short_key);

    // 短链转长链
    let long = qr.fetch_short_key("short_key_here").await?;
    println!("Long data: {:?}", long.long_data);

    // 增加二维码跳转规则
    qr.add_jump_rule(QrJumpAddArgs::new("http://example.com/qr", "pages/index/index")
        .with_appid("wx_appid")
    ).await?;

    Ok(())
}
```

### 自定义菜单

```rust
use wechat_mp::WechatMp;
use wechat_mp::custom_menu::{CustomMenu, MenuButton, MatchRule};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let menu = CustomMenu::new(client);

    // 创建自定义菜单
    let buttons = vec![
        MenuButton::click("今日歌曲", "V1001_TODAY_MUSIC"),
        MenuButton::sub_menu("菜单", vec![
            MenuButton::view("搜索", "https://www.soso.com/"),
            MenuButton::click("赞一下", "V1001_GOOD"),
        ]),
    ];
    menu.create(buttons).await?;

    // 获取自定义菜单配置
    let cfg = menu.get().await?;
    println!("菜单按钮数: {}", cfg.menu.button.len());

    // 创建个性化菜单
    let rule = MatchRule::new().with_tag_id("100");
    let cond_buttons = vec![MenuButton::click("个性化菜单", "V_PERSONAL")];
    let result = menu.add_conditional(cond_buttons, rule).await?;
    println!("个性化菜单ID: {:?}", result.menuid);

    // 测试个性化菜单匹配结果
    let matched = menu.try_match("openid").await?;
    println!("匹配的菜单数: {}", matched.button.len());

    // 删除自定义菜单（含所有个性化菜单）
    menu.delete().await?;

    Ok(())
}
```

### 素材管理

```rust
use wechat_mp::WechatMp;
use wechat_mp::material::{Material, MediaType, BatchGetMaterialArgs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WechatMp::new("your_app_id", "your_app_secret");
    let material = Material::new(client);

    // 获取素材总数
    let count = material.get_material_count().await?;
    println!("图片: {}, 视频: {}, 语音: {}, 图文: {}",
        count.image_count, count.video_count, count.voice_count, count.news_count);

    // 获取素材列表
    let list = material.batch_get_material(
        BatchGetMaterialArgs::new(MediaType::Image, 0, 10)
    ).await?;
    println!("总数: {}, 本次返回: {}", list.total_count, list.item_count);

    // 获取永久图文素材
    let news = material.get_news_material("media_id").await?;
    println!("图文数: {}", news.news_item.len());

    // 获取永久视频素材
    let video = material.get_video_material("media_id").await?;
    println!("视频地址: {:?}", video.down_url);

    // 获取二进制素材（图片/语音/缩略图）
    let bytes = material.get_raw_material("media_id").await?;
    println!("素材大小: {} 字节", bytes.len());

    // 获取临时素材
    let temp_bytes = material.get_temp_media("media_id").await?;

    // 删除永久素材
    material.delete_material("media_id").await?;

    Ok(())
}
```

## API 列表

| 分类 | 方法 | 说明 |
|------|------|------|
| **Access Token** | `token()` | 获取接口调用凭据 |
| **模板消息** | `send_message()` | 发送模板消息 |
| | `template_subscribe()` | 发送一次性订阅消息 |
| | `get_industry()` | 获取行业信息 |
| | `set_industry()` | 设置所属行业 |
| | `get_all_templates()` | 获取已选用模板列表 |
| | `query_block_tmpl_msg()` | 查询拦截模板消息 |
| **订阅通知** | `send()` | 发送订阅通知 |
| | `add_template()` | 选用模板 |
| | `del_template()` | 删除模板 |
| | `get_templates()` | 获取已有模板列表 |
| | `get_template_keywords()` | 获取模板关键词 |
| | `get_category()` | 获取类目 |
| | `get_pub_template_titles()` | 获取类目下的公共模板 |
| **群发消息** | `send_all()` | 根据标签群发 |
| | `mass_send()` | 根据 OpenID 群发 |
| | `delete()` | 删除群发消息 |
| | `get_status()` | 查询群发状态 |
| | `get_speed()` / `set_speed()` | 群发速度控制 |
| | `upload_news()` | 上传图文消息素材 |
| | `preview()` | 预览消息 |
| **自动回复** | `get_current_autoreply_info()` | 获取自动回复规则 |
| **用户管理** | `create_tag()` / `get_tags()` / `update_tag()` / `delete_tag()` | 标签管理（增删改查） |
| | `get_tag_fans()` | 获取标签下粉丝列表 |
| | `batch_tag()` / `batch_untag()` | 批量打/取消标签 |
| | `get_user_tags()` | 获取用户标签 |
| | `get_user_info()` / `batch_get_user_info()` | 获取用户信息 |
| | `get_followers()` | 获取关注用户列表 |
| | `update_remark()` | 设置用户备注名 |
| | `batch_blacklist()` / `batch_unblacklist()` | 拉黑/取消拉黑 |
| | `get_blacklist()` | 获取黑名单列表 |
| | `change_openid()` | 转换 openid |
| **二维码与短链** | `create()` | 生成带参数的二维码 |
| | `get_jump_rules()` | 获取二维码跳转规则 |
| | `add_jump_rule()` | 增加/修改二维码跳转规则 |
| | `delete_jump_rule()` | 删除二维码跳转规则 |
| | `publish_jump_rule()` | 发布二维码跳转规则 |
| | `gen_short_key()` | 长信息转短链 |
| | `fetch_short_key()` | 短链转长信息 |
| **自定义菜单** | `create()` | 创建自定义菜单 |
| | `delete()` | 删除自定义菜单 |
| | `get()` | 获取自定义菜单配置 |
| | `get_current_selfmenu_info()` | 查询自定义菜单信息 |
| | `add_conditional()` | 创建个性化菜单 |
| | `del_conditional()` | 删除个性化菜单 |
| | `try_match()` | 测试个性化菜单匹配结果 |
| **素材管理** | `get_temp_media()` / `get_temp_media_video()` | 获取临时素材 |
| | `get_hd_voice()` | 获取高清语音素材 |
| | `get_news_material()` / `get_video_material()` / `get_raw_material()` | 获取永久素材 |
| | `delete_material()` | 删除永久素材 |
| | `batch_get_material()` | 获取素材列表 |
| | `get_material_count()` | 获取素材总数 |

## 相关 Crates

- [wechat-core](https://crates.io/crates/wechat-core) - 核心功能库
- [wechat-minapp](https://crates.io/crates/wechat-minapp) - 小程序服务端 API

## 许可证

MIT
