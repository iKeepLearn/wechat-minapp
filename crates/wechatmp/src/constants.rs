//! 微信服务号 API 端点常量模块

/// wechatmp crate 当前版本
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 发送服务号模板消息的 API 端点
pub const MP_MESSAGE_SEND_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/template/send";

// ========================================
// 模板消息 (Template Message)
// ========================================

/// 发送一次性订阅消息
pub const MP_MESSAGE_TEMPLATE_SUBSCRIBE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/template/subscribe";

/// 获取行业信息
pub const MP_TEMPLATE_GET_INDUSTRY_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/template/get_industry";

/// 设置所属行业
pub const MP_TEMPLATE_SET_INDUSTRY_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/template/api_set_industry";

/// 获取已选用模板列表
pub const MP_TEMPLATE_GET_ALL_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/template/get_all_template";

/// 查询拦截模板消息
pub const MP_TEMPLATE_QUERY_BLOCK_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/template/query_block_tmpl_msg";

// ========================================
// 订阅通知 (Subscribe Notify)
// ========================================

/// 发送订阅通知
pub const MP_SUBSCRIBE_SEND_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/subscribe/bizsend";

/// 删除模板
pub const MP_SUBSCRIBE_TEMPLATE_DEL_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxopen/template/del";

/// 获取已有模板列表
pub const MP_SUBSCRIBE_TEMPLATE_LIST_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxopen/template/list";

/// 获取模板关键词
pub const MP_SUBSCRIBE_TEMPLATE_KEYWORDS_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxopen/template/library/get";

/// 获取类目
pub const MP_SUBSCRIBE_CATEGORY_LIST_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxopen/template/category/list";

/// 获取类目下的公共模板
pub const MP_SUBSCRIBE_TEMPLATE_TITLES_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxopen/template/library/list";

/// 选用模板
pub const MP_SUBSCRIBE_TEMPLATE_ADD_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/wxopen/template/add";

// ========================================
// 群发消息 (Mass Send)
// ========================================

/// 根据标签群发消息
pub const MP_MASS_SEND_ALL_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/sendall";

/// 根据 OpenID 群发消息
pub const MP_MASS_SEND_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/send";

/// 删除群发消息
pub const MP_MASS_DELETE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/delete";

/// 查询群发消息发送状态
pub const MP_MASS_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/get";

/// 获取群发速度
pub const MP_MASS_SPEED_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/speed/get";

/// 设置群发速度
pub const MP_MASS_SPEED_SET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/speed/set";

/// 上传图文消息素材
pub const MP_MEDIA_UPLOAD_NEWS_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/media/uploadnews";

/// 上传发表内容中的图片
pub const MP_MEDIA_UPLOAD_IMG_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/media/uploadimg";

/// 预览消息
pub const MP_MASS_PREVIEW_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/message/mass/preview";

// ========================================
// 自动回复
// ========================================

/// 获取自动回复规则
pub const MP_GET_AUTOREPLY_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/get_current_autoreply_info";

// ========================================
// 用户管理 (User Management)
// ========================================

/// 创建标签
pub const MP_TAG_CREATE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/create";

/// 获取标签
pub const MP_TAG_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/get";

/// 编辑标签
pub const MP_TAG_UPDATE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/update";

/// 删除标签
pub const MP_TAG_DELETE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/delete";

/// 获取标签下粉丝列表
pub const MP_TAG_FANS_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/user/tag/get";

/// 批量打标签
pub const MP_TAG_BATCH_ADD_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/members/batchtagging";

/// 批量取消标签
pub const MP_TAG_BATCH_REMOVE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/members/batchuntagging";

/// 获取用户身上的标签列表
pub const MP_TAG_GET_USER_TAGS_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/getidlist";

/// 获取用户基本信息
pub const MP_USER_INFO_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/user/info";

/// 批量获取用户基本信息
pub const MP_USER_BATCH_INFO_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/user/info/batchget";

/// 获取关注用户列表
pub const MP_USER_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/user/get";

/// 设置用户备注名
pub const MP_USER_UPDATE_REMARK_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/user/info/updateremark";

/// 拉黑用户
pub const MP_USER_BLACKLIST_ADD_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/members/batchblacklist";

/// 取消拉黑
pub const MP_USER_BLACKLIST_REMOVE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/members/batchunblacklist";

/// 获取黑名单列表
pub const MP_USER_BLACKLIST_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/tags/members/getblacklist";

/// 转换 openid
pub const MP_USER_CHANGE_OPENID_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/changeopenid";

// ========================================
// 二维码与短链 (QR Code & Short Link)
// ========================================

/// 生成带参数的二维码
pub const MP_QRCODE_CREATE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/qrcode/create";

/// 获取已设置的二维码规则
pub const MP_QRCODE_JUMP_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/qrcodejump/get";

/// 增加或修改二维码规则
pub const MP_QRCODE_JUMP_ADD_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/qrcodejump/add";

/// 删除已设置的二维码规则
pub const MP_QRCODE_JUMP_DELETE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/qrcodejump/delete";

/// 发布已设置的二维码规则
pub const MP_QRCODE_JUMP_PUBLISH_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/qrcodejump/publish";

/// 长信息转短链
pub const MP_SHORTEN_GEN_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/shorten/gen";

/// 短链转长信息
pub const MP_SHORTEN_FETCH_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/shorten/fetch";

// ========================================
// 自定义菜单 (Custom Menu)
// ========================================

/// 创建自定义菜单
pub const MP_MENU_CREATE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/menu/create";

/// 删除自定义菜单
pub const MP_MENU_DELETE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/menu/delete";

/// 查询自定义菜单信息（含官网设置）
pub const MP_MENU_GET_CURRENT_SELFMENU_INFO_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/get_current_selfmenu_info";

/// 获取自定义菜单配置（API 设置的菜单）
pub const MP_MENU_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/menu/get";

/// 创建个性化菜单
pub const MP_MENU_ADD_CONDITIONAL_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/menu/addconditional";

/// 删除个性化菜单
pub const MP_MENU_DEL_CONDITIONAL_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/menu/delconditional";

/// 测试个性化菜单匹配结果
pub const MP_MENU_TRY_MATCH_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/menu/trymatch";

// ========================================
// 素材管理 (Material)
// ========================================

/// 新增临时素材
pub const MP_MEDIA_UPLOAD_TEMP_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/media/upload";

/// 获取临时素材
pub const MP_MEDIA_GET_TEMP_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/media/get";

/// 获取高清语音素材
pub const MP_MEDIA_GET_HD_VOICE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/media/get/jssdk";

/// 上传永久素材
pub const MP_MATERIAL_ADD_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/material/add_material";

/// 删除永久素材
pub const MP_MATERIAL_DELETE_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/material/del_material";

/// 获取永久素材
pub const MP_MATERIAL_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/material/get_material";

/// 获取素材列表
pub const MP_MATERIAL_BATCH_GET_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/material/batchget_material";

/// 获取素材总数
pub const MP_MATERIAL_GET_COUNT_END_POINT: &str =
    "https://api.weixin.qq.com/cgi-bin/material/get_materialcount";
