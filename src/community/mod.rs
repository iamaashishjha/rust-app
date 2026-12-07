mod feed;
mod media;
mod posts;
mod relationships;

pub use feed::{feed, profile};
pub(crate) use media::raster;
pub use media::{profile_image, upload_profile_image};
pub use posts::{create_post, delete_post, edit_post, update_post};
pub use relationships::{relationship, reports, review_report};

use laravel::inertia::{self, Page, props};
use serde_json::Value;

fn page(title: &str, mode: &str, data: Value) -> Page {
    inertia::render("Community", props! { title, mode, data })
}

fn decode(data: Option<String>) -> laravel::Result<Value> {
    Ok(serde_json::from_str(&data.ok_or_else(|| laravel::abort(404))?)?)
}
