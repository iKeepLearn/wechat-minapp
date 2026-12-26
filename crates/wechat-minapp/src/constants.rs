//! 微信小程序 API 端点常量模块
//!
//! 该模块定义了微信小程序所有官方 API 的端点 URL 常量。
//! 这些常量用于构建完整的 API 请求地址，确保 URL 的正确性和一致性。
//!
//! # API 分类
//!
//! ## 访问令牌管理
//!
//! - [`STABLE_ACCESS_TOKEN_END_POINT`] - 获取稳定版访问令牌
//! - [`ACCESS_TOKEN_END_POINT`] - 获取普通访问令牌
//!
//! ## 用户会话管理
//!
//! - [`CHECK_SESSION_KEY_END_POINT`] - 检查会话密钥有效性
//! - [`RESET_SESSION_KEY_END_POINT`] - 重置用户会话密钥
//!
//! ## 用户信息相关
//!
//! - [`PHONE_END_POINT`] - 获取用户手机号
//! - [`AUTHENTICATION_END_POINT`] - 用户登录凭证校验
//!
//! ## 内容与媒体
//!
//! - [`QR_CODE_ENDPOINT`] - 生成小程序二维码
//! - [`MSG_SEC_CHECK_END_POINT`] - 内容安全检测
//!
//! ## 消息与模板管理
//!
//! - [`USER_NEW_TMPL_GET_CATEGORY_END_POINT`] - 获取模板类目
//! - [`USER_NEW_TMPL_GET_PUB_TEMPLATE_TITLES_END_POINT`] - 获取类目下的公共模板
//! - [`USER_NEW_TMPL_GET_PUB_TEMPLATE_KEYWORDS_END_POINT`] - 获取模板中的关键词
//! - [`USER_NEW_TMPL_ADD_TEMPLATE_END_POINT`] - 选用模板
//! - [`USER_NEW_TMPL_GET_TEMPLATE_END_POINT`] - 获取已有模板列表
//! - [`USER_NEW_TMPL_DEL_TEMPLATE_END_POINT`] - 删除模板
//! - [`CREATE_ACTIVITY_ID_END_POINT`] - 创建 activity_id
//! - [`SET_UPDATABLE_MSG_END_POINT`] - 修改动态消息
//! - [`SET_CHAT_TOOL_MSG_END_POINT`] - 修改小程序聊天工具的动态卡片消息
//! - [`SET_USER_NOTIFY_END_POINT`] - 激活与更新服务卡片
//! - [`SET_USER_NOTIFY_EXT_END_POINT`] - 更新服务卡片扩展信息
//! - [`GET_USER_NOTIFY_END_POINT`] - 查询服务卡片状态
//!
//! # 版本信息
//!
//! 这些端点对应微信小程序最新的 API 版本，会随着微信官方 API 的更新而维护。

/// wechat-minapp crate 当前版本
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 获取稳定版访问令牌的 API 端点
/// # 官方文档
///
/// [获取稳定版接口调用凭据](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/mp-access-token/getStableAccessToken.html)
pub const STABLE_ACCESS_TOKEN_END_POINT: &str = "https://api.weixin.qq.com/cgi-bin/stable_token";

/// 获取普通访问令牌的 API 端点
/// # 官方文档
///
/// [获取接口调用凭据](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/mp-access-token/getAccessToken.html)
pub const ACCESS_TOKEN_END_POINT: &str = "https://api.weixin.qq.com/cgi-bin/token";

/// 检查会话密钥有效性的 API 端点
///
/// # 官方文档
///
/// [检查加密信息是否由微信生成](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/user-login/checkSessionKey.html)
pub const CHECK_SESSION_KEY_END_POINT: &str = "https://api.weixin.qq.com/wxa/checksession";

/// 重置用户会话密钥的 API 端点
/// # 官方文档
///
/// [重置用户会话密钥](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/user-login/resetSessionKey.html)
pub const RESET_SESSION_KEY_END_POINT: &str = "https://api.weixin.qq.com/wxa/resetusersessionkey";

/// 获取用户手机号的 API 端点
///
/// # 官方文档
///
/// [获取手机号](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/user-info/phone-number/getPhoneNumber.html)
pub const PHONE_END_POINT: &str = "https://api.weixin.qq.com/wxa/business/getuserphonenumber";

/// 用户登录凭证校验的 API 端点
///
/// # 官方文档
///
/// [code2Session](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/user-login/code2Session.html)
pub const AUTHENTICATION_END_POINT: &str = "https://api.weixin.qq.com/sns/jscode2session";

/// 生成小程序小程序码的 API 端点
///
/// # 官方文档
///
/// [获取小程序码](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/qrcode-link/qr-code/getQRCode.html)
pub const QR_CODE_ENDPOINT: &str = "https://api.weixin.qq.com/wxa/getwxacode";

/// 内容安全检测的 API 端点
///
/// # 官方文档
///
/// [文本安全检测](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/sec-center/sec-check/msgSecCheck.html)
pub const MSG_SEC_CHECK_END_POINT: &str = "https://api.weixin.qq.com/wxa/msg_sec_check";

/// 多媒体内容安全识别 API 端点
///
/// 异步校验图片/音频是否含有违法违规内容（2.0 版本）
///
/// # 官方文档
///
/// [多媒体内容安全识别](https://developers.weixin.qq.com/miniprogram/dev/server/API/sec-center/sec-check/api_mediacheckasync.html)
pub const MEDIA_CHECK_ASYNC_END_POINT: &str = "https://api.weixin.qq.com/wxa/media_check_async";

/// 获取用户安全等级 API 端点
///
/// 根据提交的用户信息数据获取用户的安全等级
///
/// # 官方文档
///
/// [获取用户安全等级](https://developers.weixin.qq.com/miniprogram/dev/server/API/sec-center/safety-control-capability/api_getuserriskrank.html)
pub const GET_USER_RISK_RANK_END_POINT: &str = "https://api.weixin.qq.com/wxa/getuserriskrank";

/// HTTP 客户端的 User-Agent 字符串
pub const HTTP_CLIENT_USER_AGENT: &str = concat!(
    "wechat-minapp/",
    env!("CARGO_PKG_VERSION"),
    " (A rust sdk for wechat miniprogram server api)"
);

/// 获取 ShortLink 的 API 端点
///
/// # 官方文档
///
/// [获取 ShortLink](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/qrcode-link/short-link/generateShortLink.html)
pub const SHORT_LINK_END_POINT: &str = "https://api.weixin.qq.com/wxa/genwxashortlink";

/// 生成小程序无限制小程序码的 API 端点
///
/// # 官方文档
///
/// [获取无限制小程序码](https://developers.weixin.qq.com/miniprogram/dev/OpenApiDoc/qrcode-link/qr-code/getUnlimitedQRCode.html)
pub const UNLIMITIED_QR_CODE_ENDPOINT: &str = "https://api.weixin.qq.com/wxa/getwxacodeunlimit";

/// base url
pub const END_POINT_BASE_URL: &str = "https://api.weixin.qq.com";

/// 发送小程序模板消息的 API 端点
///
/// # 官方文档
///
/// [发送小程序模板消息](https://developers.weixin.qq.com/miniprogram/dev/server/API/mp-message-management/subscribe-message/api_sendmessage.html)
pub const TEMPLATE_MESSAGE_SEND_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/subscribe/send";

/// 检查加密信息是否由微信生成的 API 端点 (checkEncryptedData)
pub const CHECK_ENCRYPTED_DATA_END_POINT: &str =
    "https://api.weixin.qq.com/wxa/business/checkencryptedmsg";

/// 支付后获取 Unionid 的 API 端点 (getPaidUnionid)
pub const GET_PAID_UNIONID_END_POINT: &str = "https://api.weixin.qq.com/wxa/getpaidunionid";

/// 获取插件用户 openpid 的 API 端点 (getPluginOpenPId)
pub const GET_PLUGIN_OPEN_PID_END_POINT: &str = "https://api.weixin.qq.com/wxa/getpluginopenpid";

/// 获取用户 encryptKey 的 API 端点 (getUserEncryptKey)
pub const GET_USER_ENCRYPT_KEY_END_POINT: &str =
    "https://api.weixin.qq.com/wxa/business/getuserencryptkey";

/// 获取小程序二维码的 API 端点 (createQRCode)
pub const CREATE_QR_CODE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxaapp/createwxaqrcode";

/// 查询 scheme 码的 API 端点 (queryScheme)
pub const QUERY_SCHEME_END_POINT: &str = "https://api.weixin.qq.com/wxa/queryscheme";

/// 获取加密 scheme 码的 API 端点 (generateScheme)
pub const GENERATE_SCHEME_END_POINT: &str = "https://api.weixin.qq.com/wxa/generatescheme";

/// 获取 NFC 的小程序 scheme 的 API 端点 (generateNFCScheme)
pub const GENERATE_NFC_SCHEME_END_POINT: &str = "https://api.weixin.qq.com/wxa/generatenfcscheme";

/// 获取加密 URLLink 的 API 端点 (generateUrlLink)
pub const GENERATE_URL_LINK_END_POINT: &str = "https://api.weixin.qq.com/wxa/generate_urllink";

/// 查询加密 URLLink 的 API 端点 (queryUrlLink)
pub const QUERY_URL_LINK_END_POINT: &str = "https://api.weixin.qq.com/wxa/query_urllink";

/// 创建 activity_id 的 API 端点 (createActivityId)
pub const CREATE_ACTIVITY_ID_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/wxopen/activityid/create";

/// 修改动态消息的 API 端点 (setUpdatableMsg)
pub const SET_UPDATABLE_MSG_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/wxopen/updatablemsg/send";

/// 修改小程序聊天工具的动态卡片消息的 API 端点 (setChatToolMsg)
pub const SET_CHAT_TOOL_MSG_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/wxopen/chattoolmsg/send";

/// 激活与更新服务卡片的 API 端点 (setUserNotify)
pub const SET_USER_NOTIFY_END_POINT: &str = "https://api.weixin.qq.com/wxa/set_user_notify";

/// 更新服务卡片扩展信息的 API 端点 (setUserNotifyExt)
pub const SET_USER_NOTIFY_EXT_END_POINT: &str = "https://api.weixin.qq.com/wxa/set_user_notifyext";

/// 查询服务卡片状态的 API 端点 (getUserNotify)
pub const GET_USER_NOTIFY_END_POINT: &str = "https://api.weixin.qq.com/wxa/get_user_notify";

/// 获取类目的 API 端点 (getCategory)
pub const USER_NEW_TMPL_GET_CATEGORY_END_POINT: &str =
    "https://api.weixin.qq.com/wxaapi/newtmpl/getcategory";

/// 获取类目下的公共模板的 API 端点 (getPubNewTemplatetitles)
pub const USER_NEW_TMPL_GET_PUB_TEMPLATE_TITLES_END_POINT: &str =
    "https://api.weixin.qq.com/wxaapi/newtmpl/getpubtemplatetitles";

/// 获取模板中的关键词的 API 端点 (getpubnewtemplatekeywords)
pub const USER_NEW_TMPL_GET_PUB_TEMPLATE_KEYWORDS_END_POINT: &str =
    "https://api.weixin.qq.com/wxaapi/newtmpl/getpubtemplatekeywords";

/// 选用模板的 API 端点 (addwxanewtemplate)
pub const USER_NEW_TMPL_ADD_TEMPLATE_END_POINT: &str =
    "https://api.weixin.qq.com/wxaapi/newtmpl/addtemplate";

/// 获取已有模板列表的 API 端点 (getwxapubnewtemplate)
pub const USER_NEW_TMPL_GET_TEMPLATE_END_POINT: &str =
    "https://api.weixin.qq.com/wxaapi/newtmpl/gettemplate";

/// 删除模板的 API 端点 (delwxanewtemplate)
pub const USER_NEW_TMPL_DEL_TEMPLATE_END_POINT: &str =
    "https://api.weixin.qq.com/wxaapi/newtmpl/deltemplate";
