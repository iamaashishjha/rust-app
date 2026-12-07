use app::models::User;
use laravel::{db, http::client::Attachment, model::create, testing::prelude::*};

async fn member(username: &str) -> laravel::Result<User> {
    create!(User::factory() { username }).await
}

async fn publish(app: &Application, user: &User, content: &str, visibility: &str) -> laravel::Result<(i64, String)> {
    app.post("/community/posts")
        .acting_as(user)
        .from("/community")
        .form([("content", content), ("visibility", visibility)])
        .await
        .assert_redirect_back_without_errors();
    let author = user.id;
    let row = db::query!("SELECT id,slug FROM posts WHERE author_id={author} AND content={content}")
        .select_one()
        .await?
        .expect("community post created");
    Ok((row.try_get("id")?, row.try_get("slug")?))
}

#[laravel::test]
async fn community_updates_preserve_the_public_blog_and_enforce_each_audience(app: Application) -> laravel::Result<()> {
    let owner = member("owner").await?;
    let reader = member("reader").await?;
    let (_, public) = publish(&app, &owner, "A public update", "public").await?;
    let (_, members) = publish(&app, &owner, "A membership update", "members").await?;
    let (_, private) = publish(&app, &owner, "A private update", "only_me").await?;
    let (followers_id, followers) = publish(&app, &owner, "A follower update", "followers").await?;
    app.get("/community").await.assert_redirect_to("/login");
    app.get("/blog").await.assert_inertia().has_count("data.rows", 0);
    app.get(format!("/posts/{public}")).await.assert_ok();
    for slug in [&members, &private, &followers] {
        app.get(format!("/posts/{slug}")).await.assert_not_found();
    }
    app.get(format!("/posts/{members}"))
        .acting_as(&reader)
        .await
        .assert_ok();
    app.get(format!("/posts/{private}"))
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.get(format!("/posts/{private}")).acting_as(&owner).await.assert_ok();
    app.get("/community?following=true")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("data.posts", 0);
    app.post(format!("/posts/{followers_id}/engagement"))
        .acting_as(&reader)
        .form([("action", "like")])
        .await
        .assert_not_found();
    app.post("/community/members/owner/relationship")
        .acting_as(&reader)
        .form([("action", "follow")])
        .await
        .assert_redirect();
    app.get("/community?following=true")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("data.posts", 3);
    app.get(format!("/posts/{followers}"))
        .acting_as(&reader)
        .await
        .assert_ok();
    app.post(format!("/posts/{followers_id}/engagement"))
        .acting_as(&reader)
        .form([("action", "bookmark")])
        .await
        .assert_redirect();
    app.get("/audience/bookmarks")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("data.rows", 1)
        .equals("data.rows.0.content", "A follower update");
    app.post(format!("/posts/{followers_id}/engagement"))
        .acting_as(&reader)
        .form([("action", "like")])
        .await
        .assert_redirect();
    app.post("/community/members/reader/relationship")
        .acting_as(&owner)
        .form([("action", "block")])
        .await
        .assert_redirect();
    app.get("/community/members/owner")
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.get(format!("/posts/{public}"))
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.post(format!("/posts/{followers_id}/engagement"))
        .acting_as(&reader)
        .form([("action", "bookmark")])
        .await
        .assert_not_found();
    app.assert_database_count("follows", 0).await;
    app.post("/community/members/reader/relationship")
        .acting_as(&owner)
        .form([("action", "unblock")])
        .await
        .assert_redirect();
    app.get(format!("/posts/{public}")).acting_as(&reader).await.assert_ok();
    app.get(format!("/posts/{followers}"))
        .acting_as(&reader)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn owner_can_edit_and_archive_an_update_and_upload_private_media(app: Application) -> laravel::Result<()> {
    let owner = member("picture-owner").await?;
    let reader = member("picture-reader").await?;
    app.post("/community/posts")
        .acting_as(&owner)
        .from("/community")
        .form([("content", "A private album"), ("visibility", "only_me")])
        .attach("image", Attachment::fake_image("post.png", 32, 32))
        .await
        .assert_redirect_back_without_errors();
    app.post("/community/posts")
        .acting_as(&owner)
        .from("/community")
        .form([("visibility", "only_me")])
        .await
        .assert_redirect_back_with_errors(&["content"]);
    app.post("/community/posts")
        .acting_as(&owner)
        .from("/community")
        .form([("visibility", "only_me")])
        .attach("image", Attachment::fake_image("photo.png", 32, 32))
        .await
        .assert_redirect_back_without_errors();
    let author = owner.id;
    let id = db::query!("SELECT id FROM posts WHERE author_id={author} AND content='A private album'")
        .scalar::<i64>()
        .await?
        .unwrap();
    let image = format!("/post-images/{id}");
    app.get(&image).await.assert_not_found();
    app.get(&image).acting_as(&reader).await.assert_not_found();
    app.get(&image)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    app.get(format!("/community/posts/{id}/edit"))
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.post(format!("/community/posts/{id}"))
        .acting_as(&reader)
        .form([("content", "Not yours"), ("visibility", "public")])
        .await
        .assert_not_found();
    app.post(format!("/community/posts/{id}"))
        .acting_as(&owner)
        .form([("content", "Updated album"), ("visibility", "members")])
        .await
        .assert_redirect_to("/community");
    app.get(&image).acting_as(&reader).await.assert_ok();
    app.post("/community/profile-images/avatar")
        .acting_as(&owner)
        .from("/community/members/picture-owner")
        .attach("image", Attachment::fake_image("avatar.png", 32, 32))
        .await
        .assert_redirect_back_without_errors();
    app.get(format!("/community/profile-images/{author}/avatar"))
        .acting_as(&reader)
        .await
        .assert_ok();
    app.delete(format!("/community/posts/{id}"))
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.delete(format!("/community/posts/{id}"))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/community");
    app.get(&image).acting_as(&owner).await.assert_not_found();
    app.assert_database_has("posts", json!({"id":id,"status":"archived","content":"Updated album"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn member_reports_require_an_admin_to_resolve(app: Application) -> laravel::Result<()> {
    let reporter = member("reporter").await?;
    let subject = member("subject").await?;
    let admin = create!(User::factory() { role:"admin" }).await?;
    app.post("/community/members/subject/relationship")
        .acting_as(&reporter)
        .form([("action", "report"), ("reason", "Review requested")])
        .await
        .assert_redirect();
    app.get("/admin/member-reports")
        .acting_as(&subject)
        .await
        .assert_forbidden();
    app.get("/admin/member-reports")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("data.reports", 1);
    let review = format!("/admin/member-reports/{}/{}", reporter.id, subject.id);
    app.post(&review)
        .acting_as(&subject)
        .form([("status", "resolved"), ("reason", "Reviewed")])
        .await
        .assert_forbidden();
    app.post(&review)
        .acting_as(&admin)
        .form([("status", "resolved"), ("reason", "Reviewed")])
        .await
        .assert_redirect();
    app.assert_database_has(
        "member_reports",
        json!({"reporter_id":reporter.id,"subject_id":subject.id,"status":"resolved"}),
    )
    .await;
    app.assert_database_has(
        "audit_logs",
        json!({"admin_id":admin.id,"resource":"member_report","target_id":subject.id}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn community_includes_published_articles_and_discussions_follow_post_visibility(
    app: Application,
) -> laravel::Result<()> {
    let owner = member("timeline-owner").await?;
    let reader = member("timeline-reader").await?;
    let owner_id = owner.id;
    let public_post = db::query!("INSERT INTO posts (author_id,title,slug,excerpt,content,status,published_at)
        VALUES ({owner_id},'Article in the feed','article-in-the-feed','Short excerpt','Complete article body','published',now()) RETURNING id")
        .scalar::<i64>().await?.expect("article created");
    let (private_post, _) = publish(&app, &owner, "Private feed post", "only_me").await?;
    app.get("/community")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("data.posts", 1)
        .equals("data.posts.0.kind", "article")
        .equals("data.posts.0.content", "");
    app.get("/community/members/timeline-owner")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("data.posts", 1)
        .equals("data.posts.0.title", "Article in the feed");
    app.get(format!("/community/posts/{public_post}/comments"))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/community/posts/{private_post}/comments"))
        .acting_as(&reader)
        .await
        .assert_not_found();
    app.get(format!("/community/posts/{public_post}/comments"))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_json(json!([]));
    app.post(format!("/posts/{public_post}/comments"))
        .acting_as(&reader)
        .from("/community")
        .form([("content", "Commented directly from the feed")])
        .await
        .assert_redirect_back_without_errors();
    let discussion = app
        .get(format!("/community/posts/{public_post}/comments"))
        .acting_as(&reader)
        .await;
    discussion.assert_ok().assert_see("Commented directly from the feed");
    Ok(())
}
