use dotenvy::dotenv;
use std::env;
use std::sync::Arc;
use wechat_minapp::{
    HttpClient, MemoryTokenStore, ReqwestHttpClient, StableTokenProvider, TokenPolicy,
    TokenProvider, TokenStore, WechatMinapp,
};

/// 初始化测试客户端
fn setup_client() -> WechatMinapp {
    dotenv().ok();

    let app_id = env::var("WECHAT_APP_ID").expect("请设置 WECHAT_APP_ID 环境变量");
    let secret = env::var("WECHAT_APP_SECRET").expect("请设置 WECHAT_APP_SECRET 环境变量");

    let http_client: Arc<dyn HttpClient> = Arc::new(ReqwestHttpClient::new());
    let provider: Arc<dyn TokenProvider> = Arc::new(StableTokenProvider::new(
        &app_id,
        &secret,
        http_client.clone(),
    ));
    let store: Arc<dyn TokenStore> = Arc::new(MemoryTokenStore::new());

    WechatMinapp::custom(
        app_id,
        secret,
        http_client,
        provider,
        store,
        TokenPolicy::default(),
    )
}

#[tokio::test]
async fn test_get_access_token() {
    let client = setup_client();
    let token = client.token().await;

    assert!(token.is_ok());
    let token = token.unwrap();
    assert!(!token.is_empty());
}
