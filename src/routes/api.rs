use laravel::prelude::*;
use serde_json::json;

pub async fn version() -> Json<serde_json::Value> {
    Json(json!({ "laravel": laravel::VERSION }))
}

pub fn routes(route: &mut Router) {
    route.fallback(async || laravel::abort(404));
}
