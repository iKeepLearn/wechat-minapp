# wechatmp API 实现进度

> 文档总数：**136** ｜ 已实现：**60** ｜ 进度：**44.1%**

## 目录

- [基础能力（base）](#基础能力base)
- [消息与通知（notify）](#消息与通知notify)
- [用户管理（usermanage）](#用户管理usermanage)
- [素材管理（material）](#素材管理material)
- [自定义菜单（custommenu）](#自定义菜单custommenu)
- [二维码与短链](#二维码与短链)
- [客服能力（customer）](#客服能力customer)
- [数据统计（wedata）](#数据统计wedata)
- [智能能力（openpoc）](#智能能力openpoc)
- [网页开发（webdev）](#网页开发webdev)
- [草稿与发布](#草稿与发布)
- [OpenAPI 管理（apimanage）](#openapi-管理apimanage)

---

## 基础能力（base）

**进度：2/5** ⚠️

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 获取接口调用凭据 | ✅ | `wechat_core::WechatCore::token()` |
| 获取稳定版接口调用凭据 | ✅ | `StableToken` |
| 获取微信 API 服务器 IP | ❌ | |
| 获取微信推送服务器 IP | ❌ | |
| 网络通信检测 | ❌ | |

---

## 消息与通知（notify）

**进度：23/23** ✅

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 发送模板消息 | ✅ | `TemplateMessage::send_message()` |
| 发送一次性订阅消息 | ✅ | `TemplateMessage::template_subscribe()` |
| 获取行业信息 | ✅ | `TemplateMessage::get_industry()` |
| 设置所属行业 | ✅ | `TemplateMessage::set_industry()` |
| 获取已选用模板列表 | ✅ | `TemplateMessage::get_all_templates()` |
| 查询拦截模板消息 | ✅ | `TemplateMessage::query_block_tmpl_msg()` |
| 发送订阅通知 | ✅ | `SubscribeNotify::send()` |
| 删除模板 | ✅ | `SubscribeNotify::del_template()` |
| 获取已有模板列表 | ✅ | `SubscribeNotify::get_templates()` |
| 获取模板关键词 | ✅ | `SubscribeNotify::get_template_keywords()` |
| 获取类目 | ✅ | `SubscribeNotify::get_category()` |
| 获取类目模板 | ✅ | `SubscribeNotify::get_pub_template_titles()` |
| 选用模板 | ✅ | `SubscribeNotify::add_template()` |
| 根据标签群发消息 | ✅ | `MassMessage::send_all()` |
| 根据 OpenID 群发消息 | ✅ | `MassMessage::mass_send()` |
| 删除群发消息 | ✅ | `MassMessage::delete()` |
| 查询群发消息发送状态 | ✅ | `MassMessage::get_status()` |
| 获取群发速度 | ✅ | `MassMessage::get_speed()` |
| 设置群发速度 | ✅ | `MassMessage::set_speed()` |
| 上传图文消息素材 | ✅ | `MassMessage::upload_news()` |
| 预览消息 | ✅ | `MassMessage::preview()` |
| 获取自动回复规则 | ✅ | `AutoReply::get_current_autoreply_info()` |
| 上传发表内容中的图片 | ⚠️ | 需 multipart 支持，暂未实现 |

> 注：「上传发表内容中的图片」需要 multipart/form-data，当前 `RequestBuilder` 不支持。

---

## 用户管理（usermanage）

**进度：16/16** ✅

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 获取用户信息 | ✅ | `User::get_user_info()` |
| 批量获取用户信息 | ✅ | `User::batch_get_user_info()` |
| 获取关注用户列表 | ✅ | `User::get_followers()` |
| 设置备注名 | ✅ | `User::update_remark()` |
| 获取用户标签 | ✅ | `User::get_user_tags()` |
| 创建标签 | ✅ | `User::create_tag()` |
| 删除标签 | ✅ | `User::delete_tag()` |
| 编辑标签 | ✅ | `User::update_tag()` |
| 获取标签 | ✅ | `User::get_tags()` |
| 获取标签粉丝 | ✅ | `User::get_tag_fans()` |
| 批量打标签 | ✅ | `User::batch_tag()` |
| 批量取消标签 | ✅ | `User::batch_untag()` |
| 拉黑用户 | ✅ | `User::batch_blacklist()` |
| 取消拉黑 | ✅ | `User::batch_unblacklist()` |
| 获取黑名单 | ✅ | `User::get_blacklist()` |
| 转换 openid | ✅ | `User::change_openid()` |

---

## 素材管理（material）

**进度：6/9** ⚠️

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 新增临时素材 | ⚠️ | 需 multipart 支持，暂未实现 |
| 获取临时素材 | ✅ | `Material::get_temp_media()` / `get_temp_media_video()` |
| 获取高清语音素材 | ✅ | `Material::get_hd_voice()` |
| 上传永久素材 | ⚠️ | 需 multipart 支持，暂未实现 |
| 删除永久素材 | ✅ | `Material::delete_material()` |
| 获取永久素材 | ✅ | `Material::get_news_material()` / `get_video_material()` / `get_raw_material()` |
| 获取素材列表 | ✅ | `Material::batch_get_material()` |
| 获取素材总数 | ✅ | `Material::get_material_count()` |
| 上传图片 | ⚠️ | 需 multipart 支持，暂未实现 |

> 注：上传类接口（新增临时素材、上传永久素材、上传图片）需要 multipart/form-data，当前 `RequestBuilder` 不支持。
> 获取类接口中，图片/语音等二进制素材通过 `to_raw()` 返回原始字节，图文/视频等 JSON 类型提供专门的解析方法。

---

## 自定义菜单（custommenu）

**进度：7/7** ✅

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 创建自定义菜单 | ✅ | `CustomMenu::create()` |
| 删除自定义菜单 | ✅ | `CustomMenu::delete()` |
| 查询自定义菜单信息 | ✅ | `CustomMenu::get_current_selfmenu_info()` |
| 获取自定义菜单配置 | ✅ | `CustomMenu::get()` |
| 创建个性化菜单 | ✅ | `CustomMenu::add_conditional()` |
| 删除个性化菜单 | ✅ | `CustomMenu::del_conditional()` |
| 测试个性化菜单匹配结果 | ✅ | `CustomMenu::try_match()` |

---

## 二维码与短链

**进度：7/7** ✅

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 生成二维码 | ✅ | `QrCode::create()` |
| 获取二维码规则 | ✅ | `QrCode::get_jump_rules()` |
| 增加、修改规则 | ✅ | `QrCode::add_jump_rule()` |
| 删除规则 | ✅ | `QrCode::delete_jump_rule()` |
| 发布规则 | ✅ | `QrCode::publish_jump_rule()` |
| 长链转短链 | ✅ | `QrCode::gen_short_key()` |
| 短链转长链 | ✅ | `QrCode::fetch_short_key()` |

---

## 客服能力（customer）

**进度：0/15** ❌

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 添加客服账号 | ❌ | |
| 修改客服账号 | ❌ | |
| 删除客服账号 | ❌ | |
| 设置客服头像 | ❌ | |
| 获取所有客服账号 | ❌ | |
| 获取在线客服列表 | ❌ | |
| 邀请绑定客服账号 | ❌ | |
| 发送客服消息 | ❌ | |
| 客服输入状态 | ❌ | |
| 创建会话 | ❌ | |
| 关闭会话 | ❌ | |
| 获取客户会话状态 | ❌ | |
| 获取客服会话列表 | ❌ | |
| 获取未接入会话列表 | ❌ | |
| 获取聊天记录 | ❌ | |

---

## 数据统计（wedata）

**进度：0/21** ❌

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 用户增减数据 | ❌ | |
| 累计用户数据 | ❌ | |
| 图文群发每日数据 | ❌ | |
| 群发总数据 | ❌ | |
| 内容概况 | ❌ | |
| 内容详情 | ❌ | |
| 内容阅读 | ❌ | |
| 内容分享 | ❌ | |
| 阅读概况 | ❌ | |
| 阅读分时 | ❌ | |
| 转发概况 | ❌ | |
| 转发分时 | ❌ | |
| 消息概况 | ❌ | |
| 被动回复概要 | ❌ | |
| 被动回复分布 | ❌ | |
| 分时数据 | ❌ | |
| 分布数据 | ❌ | |
| 周数据 | ❌ | |
| 月数据 | ❌ | |
| 周分布 | ❌ | |
| 月分布 | ❌ | |

---

## 智能能力（openpoc）

**进度：0/12** ❌

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 身份证识别 | ❌ | |
| 银行卡识别 | ❌ | |
| 驾驶证识别 | ❌ | |
| 行驶证识别 | ❌ | |
| 营业执照识别 | ❌ | |
| 通用识别 | ❌ | |
| 二维码识别 | ❌ | |
| 图片裁剪 | ❌ | |
| 微信翻译 | ❌ | |
| 菜单识别 | ❌ | |
| 上传语音 | ❌ | |
| 语音识别结果 | ❌ | |

---

## 网页开发（webdev）

**进度：0/5** ❌

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 换取授权凭证 | ❌ | |
| 刷新授权凭证 | ❌ | |
| 检验授权凭证 | ❌ | |
| 获取用户信息 | ❌ | |
| 获取 JS-SDK ticket | ❌ | |

---

## 草稿与发布

**进度：0/11** ❌

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 新增草稿 | ❌ | |
| 更新草稿 | ❌ | |
| 删除草稿 | ❌ | |
| 获取草稿总数 | ❌ | |
| 获取草稿列表 | ❌ | |
| 获取草稿详情 | ❌ | |
| 发布草稿 | ❌ | |
| 发布状态查询 | ❌ | |
| 删除发布文章 | ❌ | |
| 获取已发布列表 | ❌ | |
| 获取图文信息 | ❌ | |

---

## OpenAPI 管理（apimanage）

**进度：0/5** ❌

| 文档 | 实现 | 模块/方法 |
|------|------|-----------|
| 查询 API 调用额度 | ❌ | |
| 重置 API 调用次数 | ❌ | |
| 使用 AppSecret 重置 API 调用次数 | ❌ | |
| 重置指定 API 调用次数 | ❌ | |
| 查询 rid 信息 | ❌ | |

---

## 统计汇总

| 类别 | 文档数 | 已实现 | 进度 |
|------|--------|--------|------|
| 消息与通知（notify） | 23 | 22 | 96% |
| 基础能力（base） | 5 | 2 | 40% |
| 用户管理（usermanage） | 16 | 16 | 100% |
| 素材管理（material） | 9 | 6 | 67% |
| 自定义菜单（custommenu） | 7 | 7 | 100% |
| 二维码与短链 | 7 | 7 | 100% |
| 客服能力（customer） | 15 | 0 | 0% |
| 数据统计（wedata） | 21 | 0 | 0% |
| 智能能力（openpoc） | 12 | 0 | 0% |
| 网页开发（webdev） | 5 | 0 | 0% |
| 草稿与发布 | 11 | 0 | 0% |
| OpenAPI 管理（apimanage） | 5 | 0 | 0% |
| **总计** | **136** | **60** | **44.1%** |

> 注：「上传发表内容中的图片」因需 multipart 支持暂未实现，已计入消息与通知分类但标记为未完成。
