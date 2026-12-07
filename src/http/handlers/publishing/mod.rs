mod admin;
mod engagement;
mod posts;

pub use admin::*;
pub use engagement::*;
pub use posts::*;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::Value;

use crate::models::User;

fn role(user: &User, expected: &str) -> laravel::Result<()> {
    if user.role != expected {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn page(title: &str, mode: &str, data: Value) -> Page {
    inertia::render("Publishing", props! { title, mode, data })
}

fn decode(data: Option<String>) -> laravel::Result<Value> {
    match data {
        Some(data) => Ok(serde_json::from_str(&data)?),
        None => Err(laravel::abort(404)),
    }
}

#[laravel::auth::page(home)]
pub async fn dashboard(user: Authenticated<User>) -> Redirect {
    Redirect::to(match user.role.as_str() {
        "admin" => "/admin",
        "author" => "/author",
        _ => "/community",
    })
}

#[laravel::query]
pub struct Filters {
    q: Option<String>,
    item: Option<String>,
    sort: Option<String>,
    #[default]
    page: i64,
}

impl Filters {
    fn offset(&self) -> i64 {
        (self.page.clamp(1, 10_000) - 1) * 20
    }

    fn search(&self) -> String {
        self.q.as_deref().unwrap_or_default().chars().take(120).collect()
    }
}

pub async fn notifications(user: Authenticated<User>) -> laravel::Result<Page> {
    let id = user.id;
    let data = db::query!(
        "SELECT coalesce(jsonb_agg(to_jsonb(n)), '[]')::text FROM (
        SELECT id, message, read_at, created_at FROM notifications WHERE user_id={id} ORDER BY id DESC LIMIT 100
    ) n"
    )
    .scalar::<String>()
    .await?;
    Ok(page("Notifications", "notifications", decode(data)?))
}

pub async fn read_notifications(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let id = user.id;
    db::query!("UPDATE notifications SET read_at=now() WHERE user_id={id} AND read_at IS NULL")
        .update()
        .await?;
    Ok(Redirect::back())
}
