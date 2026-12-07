use app::{models::User, seeders};
use laravel::auth::ResetPasswordEmail;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{db, model::create};

async fn account(role: &str) -> laravel::Result<User> {
    create!(User::factory() { role }).await
}

#[laravel::test]
async fn registration_ignores_roles_and_accounts_can_log_in_and_out(app: Application) {
    let registration = app
        .post("/register")
        .form([
            ("name", "A Reader"),
            ("username", "readerone"),
            ("email", "reader@example.test"),
            ("password", "long-secret-42!"),
            ("password_confirmation", "long-secret-42!"),
            ("role", "admin"),
        ])
        .await;
    registration.assert_redirect_to("/verify-email").assert_authenticated();
    app.assert_database_has(
        "users",
        json!({"email":"reader@example.test","role":"audience","status":"active"}),
    )
    .await;
    app.post("/logout")
        .with_cookies_from(&registration)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.post("/login")
        .form([("email", "reader@example.test"), ("password", "long-secret-42!")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();
}

#[laravel::test]
async fn users_can_recover_a_password(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let user = account("audience").await?;
    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();
    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "another-secret!"),
            ("password_confirmation", "another-secret!"),
        ])
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "another-secret!")])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn roles_and_current_account_status_control_access(app: Application) -> laravel::Result<()> {
    let admin = account("admin").await?;
    let author = account("author").await?;
    let audience = account("audience").await?;
    app.get("/admin").acting_as(&admin).await.assert_ok();
    app.get("/admin/users").acting_as(&admin).await.assert_ok();
    app.get("/admin").acting_as(&author).await.assert_forbidden();
    app.get("/author").acting_as(&author).await.assert_ok();
    app.get("/author").acting_as(&audience).await.assert_forbidden();
    app.get("/audience").acting_as(&audience).await.assert_ok();
    app.get("/posts/anything").await.assert_not_found();
    let login = app
        .post("/login")
        .form([("email", audience.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&audience);
    let url = format!("/admin/users/{}", audience.id);
    for (action, status) in [("suspend", "suspended"), ("restore", "active"), ("ban", "banned")] {
        app.post(&url)
            .acting_as(&admin)
            .form([("action", action), ("reason", "Test moderation")])
            .await
            .assert_redirect();
        app.assert_database_has("users", json!({"id":audience.id,"status":status}))
            .await;
    }
    app.get("/audience").with_cookies_from(&login).await.assert_forbidden();
    app.post("/login")
        .form([("email", audience.email.as_str()), ("password", "password")])
        .await
        .assert_forbidden();
    app.post(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .form([("action", "ban"), ("reason", "Self ban")])
        .await
        .assert_forbidden();
    app.assert_database_count("audit_logs", 3).await;
    Ok(())
}

async fn draft(app: &Application, author: &User) -> laravel::Result<(i64, String)> {
    app.post("/author/posts")
        .acting_as(author)
        .json(json!({
            "title":"A practical guide","excerpt":"Summary","content":"# Introduction\n\nSome body text."
        }))
        .await
        .assert_redirect();
    let owner = author.id;
    let row = db::query!("SELECT id,slug FROM posts WHERE author_id={owner} ORDER BY id DESC LIMIT 1")
        .select_one()
        .await?
        .expect("created post");
    Ok((row.try_get("id")?, row.try_get("slug")?))
}

#[laravel::test]
async fn articles_follow_review_and_publishing_transitions(app: Application) -> laravel::Result<()> {
    let admin = account("admin").await?;
    let author = account("author").await?;
    let other = account("author").await?;
    let reader = account("audience").await?;
    let (id, slug) = draft(&app, &author).await?;
    let author_flow = format!("/author/posts/{id}/workflow");
    let admin_flow = format!("/admin/posts/{id}/workflow");
    let edit = format!("/author/posts/{id}");
    let article = format!("/posts/{slug}");
    app.get(&article).acting_as(&reader).await.assert_not_found();
    app.patch(&edit)
        .acting_as(&other)
        .json(json!({"title":"Stolen","content":"Stolen"}))
        .await
        .assert_not_found();
    app.patch(&edit)
        .acting_as(&author)
        .json(json!({"title":"Updated","content":"Updated text"}))
        .await
        .assert_redirect();
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "publish")])
        .await
        .assert_status(409);
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "submit")])
        .await
        .assert_redirect();
    app.post(&admin_flow)
        .acting_as(&author)
        .form([("action", "approve"), ("reason", "Self-approved")])
        .await
        .assert_forbidden();
    app.post(&admin_flow)
        .acting_as(&admin)
        .form([("action", "reject"), ("reason", "Expand the example")])
        .await
        .assert_redirect();
    app.assert_database_has(
        "posts",
        json!({"id":id,"status":"rejected","moderation_reason":"Expand the example"}),
    )
    .await;
    app.patch(&edit)
        .acting_as(&author)
        .json(json!({"title":"Updated","content":"Expanded text"}))
        .await
        .assert_redirect();
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "submit")])
        .await
        .assert_redirect();
    app.post(&admin_flow)
        .acting_as(&admin)
        .form([("action", "approve"), ("reason", "Ready for publication")])
        .await
        .assert_redirect();
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "schedule"), ("scheduled_at", "2090-12-07T12:00:00Z")])
        .await
        .assert_redirect();
    app.get(&article).acting_as(&reader).await.assert_not_found();
    app::http::handlers::publishing::publish_due().await?;
    app.assert_database_has("posts", json!({"id":id,"status":"approved"}))
        .await;
    db::query!("UPDATE posts SET scheduled_at=now()-interval '1 minute' WHERE id={id}")
        .update()
        .await?;
    app::http::handlers::publishing::publish_due().await?;
    app.get(&article).acting_as(&reader).await.assert_ok();
    app.post(&admin_flow)
        .acting_as(&admin)
        .form([("action", "disable"), ("reason", "Investigating a report")])
        .await
        .assert_redirect();
    app.get(&article).acting_as(&reader).await.assert_not_found();
    app.post(format!("/posts/{id}/comments"))
        .acting_as(&reader)
        .form([("content", "Hidden")])
        .await
        .assert_not_found();
    app.post(&admin_flow)
        .acting_as(&admin)
        .form([("action", "restore"), ("reason", "Review completed")])
        .await
        .assert_redirect();
    app.get(&article).acting_as(&reader).await.assert_ok();
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "unpublish")])
        .await
        .assert_redirect();
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "submit")])
        .await
        .assert_redirect();
    app.post(&admin_flow)
        .acting_as(&admin)
        .form([("action", "approve"), ("reason", "Ready again")])
        .await
        .assert_redirect();
    app.post(&author_flow)
        .acting_as(&author)
        .form([("action", "publish")])
        .await
        .assert_redirect();
    app.assert_database_has("posts", json!({"id":id,"status":"published"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn readers_can_engage_and_admins_can_moderate_comments(app: Application) -> laravel::Result<()> {
    let author = account("author").await?;
    let reader = account("audience").await?;
    let admin = account("admin").await?;
    let (id, slug) = draft(&app, &author).await?;
    db::query!("UPDATE posts SET status='published',published_at=now() WHERE id={id}")
        .update()
        .await?;
    let endpoint = format!("/posts/{id}/engagement");
    for (action, value) in [
        ("like", ""),
        ("like", ""),
        ("react", "love"),
        ("react", "wow"),
        ("bookmark", ""),
        ("share", ""),
        ("share", ""),
        ("report", "Check this article"),
    ] {
        app.post(&endpoint)
            .acting_as(&reader)
            .form([("action", action), ("value", value)])
            .await
            .assert_redirect()
            .assert_session_missing("errors");
    }
    app.assert_database_count("post_likes", 1).await;
    app.assert_database_count("post_reactions", 1).await;
    app.assert_database_has(
        "post_reactions",
        json!({"post_id":id,"user_id":reader.id,"reaction":"wow"}),
    )
    .await;
    app.assert_database_count("post_shares", 1).await;
    app.assert_database_count("bookmarks", 1).await;
    app.assert_database_count("reports", 1).await;
    for _ in 0..2 {
        app.get(format!("/posts/{slug}")).acting_as(&reader).await.assert_ok();
    }
    app.assert_database_count("post_views", 1).await;
    let comments = format!("/posts/{id}/comments");
    app.post(&comments)
        .acting_as(&reader)
        .form([("content", "Good article")])
        .await
        .assert_redirect();
    let top = db::query!("SELECT id FROM comments WHERE post_id={id}")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.post(&comments)
        .acting_as(&author)
        .json(json!({"content":"Thank you","parent_id":top}))
        .await
        .assert_redirect();
    app.assert_database_has("comments", json!({"parent_id":top,"content":"Thank you"}))
        .await;
    let comment = format!("/comments/{top}");
    app.patch(&comment)
        .acting_as(&author)
        .form([("content", "Someone else's text")])
        .await
        .assert_not_found();
    app.patch(&comment)
        .acting_as(&reader)
        .form([("content", "Great article")])
        .await
        .assert_redirect();
    let moderation = format!("/admin/comments/{top}");
    app.post(&moderation)
        .acting_as(&admin)
        .form([("action", "remove"), ("reason", "Test removal")])
        .await
        .assert_redirect();
    app.assert_database_has("comments", json!({"id":top,"status":"removed"}))
        .await;
    app.post(&moderation)
        .acting_as(&admin)
        .form([("action", "restore"), ("reason", "Test restoration")])
        .await
        .assert_redirect();
    app.delete(&comment).acting_as(&reader).await.assert_redirect();
    app.assert_database_has("comments", json!({"id":top,"status":"deleted","content":""}))
        .await;
    for action in ["unlike", "unreact", "unbookmark"] {
        app.post(&endpoint)
            .acting_as(&reader)
            .form([("action", action)])
            .await
            .assert_redirect();
    }
    app.assert_database_count("post_likes", 0).await;
    app.assert_database_count("post_reactions", 0).await;
    app.assert_database_count("bookmarks", 0).await;
    Ok(())
}

#[laravel::test]
async fn seeding_twice_keeps_one_copy_of_development_data(app: Application) {
    app.seed(seeders::database).await;
    app.seed(seeders::database).await;
    app.assert_database_count("roles", 3).await;
    app.assert_database_count("users", 9).await;
    app.assert_database_count("posts", 13).await;
    app.assert_database_count("comments", 2).await;
    app.assert_database_has("users", json!({"username":"admin","role":"admin","status":"active"}))
        .await;
    for username in ["ethan", "sarah", "michael"] {
        app.assert_database_has("users", json!({"username":username,"role":"author"}))
            .await;
    }
    for username in ["alice", "bob", "charlie", "david", "emily"] {
        app.assert_database_has("users", json!({"username":username,"role":"audience"}))
            .await;
    }
    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "ChangeMe_Admin_2026!")])
        .await
        .assert_authenticated();
}

#[laravel::test]
async fn featured_images_obey_article_visibility_and_upload_validation(app: Application) -> laravel::Result<()> {
    let author = account("author").await?;
    let reader = account("audience").await?;
    let (id, _) = draft(&app, &author).await?;
    let upload = format!("/author/posts/{id}/image");
    let image = format!("/post-images/{id}");
    app.post(&upload)
        .from(&format!("/author/posts/{id}/edit"))
        .acting_as(&author)
        .attach("image", Attachment::fake("cover.svg", 1))
        .await
        .assert_redirect_back_with_errors(&["image"]);
    app.post(&upload)
        .from(&format!("/author/posts/{id}/edit"))
        .acting_as(&author)
        .attach("image", Attachment::fake_image("cover.png", 32, 32))
        .await
        .assert_redirect_back_without_errors();
    app.get(&image).await.assert_not_found();
    app.get(&image).acting_as(&reader).await.assert_not_found();
    app.get(&image)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    db::query!("UPDATE posts SET status='published',published_at=now() WHERE id={id}")
        .update()
        .await?;
    app.get(&image)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    app.get(&image)
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store");
    Ok(())
}

#[laravel::test]
async fn viewers_can_favorite_author_profiles_and_browse_their_personalized_feed(
    app: Application,
) -> laravel::Result<()> {
    let author = account("author").await?;
    let reader = account("audience").await?;
    let (id, _) = draft(&app, &author).await?;
    db::query!("UPDATE posts SET status='published',published_at=now() WHERE id={id}")
        .update()
        .await?;
    // Factory usernames are generated independently of the signup rules.
    let username = "folioscribe";
    let author_id = author.id;
    db::query!("UPDATE users SET username={username} WHERE id={author_id}")
        .update()
        .await?;
    app.get("/authors/folioscribe").acting_as(&reader).await.assert_ok();
    for _ in 0..2 {
        app.post("/authors/folioscribe/favorite")
            .from("/authors/folioscribe")
            .acting_as(&reader)
            .form([("action", "favorite")])
            .await
            .assert_redirect_back_without_errors();
    }
    app.assert_database_count("favorite_authors", 1).await;
    app.get("/audience/feed?sort=personalized")
        .acting_as(&reader)
        .await
        .assert_ok();
    app.post("/authors/folioscribe/favorite")
        .from("/authors/folioscribe")
        .acting_as(&reader)
        .form([("action", "unfavorite")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_count("favorite_authors", 0).await;
    Ok(())
}

#[laravel::test]
async fn email_verification_allows_the_operator_to_bootstrap_the_first_admin(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let operator = User::factory().unverified().create().await?;
    let command = ["publishing:first-admin", operator.email.as_str()];
    app.command_args(command).await.assert_failed();
    app.post("/verify-email").acting_as(&operator).await.assert_redirect();
    let messages = mail.queued::<laravel::auth::VerificationEmail>();
    app.get(&messages[0].mailable().url)
        .acting_as(&operator)
        .await
        .assert_redirect_to("/dashboard");
    app.command_args(command).await.assert_successful();
    app.command_args(command).await.assert_failed();
    app.assert_database_has("users", json!({"id":operator.id,"role":"admin"}))
        .await;
    app.assert_database_has("audit_logs", json!({"admin_id":operator.id,"action":"bootstrap"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn visitors_can_read_published_articles_but_cannot_interact_or_see_private_articles(
    app: Application,
) -> laravel::Result<()> {
    let author = account("author").await?;
    let (published, slug) = draft(&app, &author).await?;
    let (_, draft_slug) = draft(&app, &author).await?;
    db::query!("UPDATE posts SET status='published',published_at=now() WHERE id={published}")
        .update()
        .await?;
    app.get("/blog?q=A+practical")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("data.rows", 1)
        .equals("data.rows.0.slug", &slug);
    for uri in ["/blog/categories", "/blog/tags"] {
        app.get(uri).await.assert_ok();
    }
    app.get(format!("/posts/{slug}"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("data.slug", &slug)
        .has_count("data.comments", 0);
    app.get(format!("/posts/{draft_slug}")).await.assert_not_found();
    app.post(format!("/posts/{published}/engagement"))
        .form([("action", "react"), ("value", "love")])
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("post_views", 0).await;
    app.assert_database_count("post_reactions", 0).await;
    db::query!("UPDATE posts SET status='disabled' WHERE id={published}")
        .update()
        .await?;
    app.get(format!("/posts/{slug}")).await.assert_not_found();
    Ok(())
}
