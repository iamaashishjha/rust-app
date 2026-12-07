use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn visitors_can_browse_the_public_homepage_and_the_workspace_requires_an_account(
    app: Application,
) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Publishing")
        .equals("mode", "feed");
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/audience/bookmarks").await.assert_redirect_to("/login");
    let user = User::factory().create().await?;
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/community");
    app.get("/welcome").acting_as(&user).await.assert_ok();
    Ok(())
}
