use laravel::testing::prelude::*;

#[laravel::test]
async fn redirects_keep_https_behind_the_lerd_proxy(app: Application) {
    app.get("http://devopcode-rust.test/")
        .header("x-forwarded-proto", "https")
        .await
        .assert_header("location", "https://devopcode-rust.test/login");
}
