use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_version_endpoint_requires_an_account(app: Application) -> laravel::Result<()> {
    app.get("/api/version").await.assert_redirect_to("/login");
    let user = User::factory().create().await?;
    app.get("/api/version")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
    Ok(())
}

#[laravel::test]
async fn process_liveness_is_public(app: Application) {
    app.get("/healthz").await.assert_ok().assert_see("OK");
}
