use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn unknown_api_routes_return_json_not_found(app: Application) {
    app.get("/api/does-not-exist")
        .await
        .assert_not_found()
        .assert_json(json!({ "message": "Not Found" }));
}

#[laravel::test]
async fn posts_to_unknown_api_routes_return_json_not_found(app: Application) {
    app.post("/api/does-not-exist")
        .await
        .assert_not_found()
        .assert_json(json!({ "message": "Not Found" }));
}
