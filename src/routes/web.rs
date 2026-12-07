use laravel::auth::{Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::community;
use crate::http::handlers::{accounts, publishing as p, welcome};
use crate::http::middleware::active_account;

pub fn routes(route: &mut Router) {
    route.get("/healthz", async || "OK");
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", accounts::login_page);
        route
            .post("/login", accounts::login)
            .middleware(Throttle::per_minute(8).bucket("login"));
        route.get("/register", accounts::register_page);
        route
            .post("/register", accounts::register)
            .middleware(Throttle::per_minute(5).bucket("register"));
        route.get("/forgot-password", accounts::forgot_page);
        route
            .post("/forgot-password", accounts::forgot)
            .middleware(Throttle::per_minute(5).bucket("forgot"));
        route.get("/reset-password/{token}", accounts::reset_page);
        route
            .post("/reset-password", accounts::reset)
            .middleware(Throttle::per_minute(8).bucket("reset"));
    });

    route.middleware(active_account).group(|route| {
        route.get("/", p::home);
        route.get("/blog", p::public_feed);
        route.get("/blog/categories", p::public_categories);
        route.get("/blog/tags", p::public_tags);
        route.get("/authors/{username}", p::author_profile);
        route.get("/posts/{slug}", p::show);
        route.get("/post-images/{id}", p::image);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", accounts::logout);
        route.middleware(active_account).group(|route| {
            route.get("/dashboard", p::dashboard);
            route.get("/community", community::feed);
            route.get("/community/posts/{id}/comments", p::discussion);
            route.get("/community/members/{username}", community::profile);
            route
                .post("/community/members/{username}/relationship", community::relationship)
                .middleware(Throttle::per_minute(25).bucket("community-relationships"));
            route
                .post("/community/posts", community::create_post)
                .middleware(Throttle::per_minute(12).bucket("community-posts"));
            route.get("/community/posts/{id}/edit", community::edit_post);
            route
                .post("/community/posts/{id}", community::update_post)
                .middleware(Throttle::per_minute(12).bucket("community-edits"));
            route.delete("/community/posts/{id}", community::delete_post);
            route.get("/community/profile-images/{id}/{slot}", community::profile_image);
            route
                .post("/community/profile-images/{slot}", community::upload_profile_image)
                .middleware(Throttle::per_minute(8).bucket("community-profile-images"));
            route.get("/admin/member-reports", community::reports);
            route.post("/admin/member-reports/{reporter}/{subject}", community::review_report);

            route.get("/welcome", welcome::show);
            route.get("/up", async || "OK");
            route.get("/api/version", crate::routes::api::version);
            route.get("/greeting", async || "Hello World");
            route.get("/verify-email", accounts::verification_page);
            route
                .post("/verify-email", accounts::resend)
                .middleware(Throttle::per_minute(5).bucket("verify-resend"));
            route
                .get("/verify-email/{id}/{hash}", accounts::verify)
                .middleware(Throttle::per_minute(8).bucket("verify"));
            route.get("/profile", accounts::profile);
            route.patch("/profile", accounts::update_profile);
            route.get("/settings", accounts::profile);
            route.get("/notifications", p::notifications);
            route.post("/notifications/read", p::read_notifications);

            route.get("/audience", p::feed);
            route.get("/audience/feed", p::feed);
            route.get("/audience/categories", p::categories);
            route.get("/audience/tags", p::tags);
            route.get("/audience/bookmarks", p::bookmarks);
            route.get("/audience/history", p::history);
            route.get("/audience/profile", accounts::profile);
            route
                .post("/authors/{username}/favorite", p::favorite_author)
                .middleware(Throttle::per_minute(20).bucket("favorites"));
            route
                .post("/posts/{id}/engagement", p::engage)
                .middleware(Throttle::per_minute(35).bucket("engagement"));
            route
                .post("/posts/{id}/comments", p::comment)
                .middleware(Throttle::per_minute(15).bucket("comments"));
            route.patch("/comments/{id}", p::edit_comment);
            route.delete("/comments/{id}", p::delete_comment);

            route.get("/author", p::author_dashboard);
            route.get("/author/posts", p::author_posts);
            route.get("/author/posts/create", p::editor);
            route.post("/author/posts", p::create_post);
            route.get("/author/posts/{id}/edit", p::edit);
            route.patch("/author/posts/{id}", p::update_post);
            route
                .post("/author/posts/{id}/image", p::upload_image)
                .middleware(Throttle::per_minute(10).bucket("images"));
            route.get("/author/posts/{id}/preview", p::preview);
            route.post("/author/posts/{id}/workflow", p::author_transition);
            route.get("/author/submissions", p::author_submissions);
            route.get("/author/analytics", p::author_dashboard);
            route.get("/author/comments", p::author_comments);

            route.get("/admin", p::admin_dashboard);
            route.get("/admin/posts/pending", p::admin_pending);
            route.get("/admin/posts/{id}/preview", p::preview_admin);
            route.post("/admin/posts/{id}/workflow", p::admin_transition);
            route.post("/admin/users", p::create_user);
            route.post("/admin/users/{id}", p::manage_user);
            route.post("/admin/comments/{id}", p::moderate_comment);
            route.post("/admin/reports/{id}", p::moderate_report);
            route.post("/admin/{section}/taxonomy", p::taxonomy);
            for section in [
                "users",
                "authors",
                "audience",
                "posts",
                "comments",
                "reports",
                "categories",
                "tags",
                "audit-logs",
            ] {
                route.get(
                    &format!("/admin/{section}"),
                    move |user: Authenticated<crate::models::User>, Query(filters): Query<p::AdminFilters>| async move {
                        p::admin_section(user, section, filters).await
                    },
                );
            }
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
