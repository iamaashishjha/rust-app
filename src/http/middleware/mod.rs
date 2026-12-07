mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn active_account(
    auth: laravel::auth::Auth<crate::models::User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| user.status != "active") {
        auth.logout().await?;
        return Err(laravel::abort(403));
    }
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "cache-control",
        laravel::http::HeaderValue::from_static("private, no-store"),
    );
    Ok(response)
}
