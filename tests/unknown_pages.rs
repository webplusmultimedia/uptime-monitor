use laravel::testing::prelude::*;

#[laravel::test]
async fn unknown_pages_render_the_error_page(app: Application) {
    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error", json!({ "status": 404, "message": "Not Found" }));
}

#[laravel::test]
async fn forms_posted_to_unknown_pages_are_not_found(app: Application) {
    app.post("/does-not-exist")
        .form([("name", "Ada")])
        .await
        .assert_not_found();
}
