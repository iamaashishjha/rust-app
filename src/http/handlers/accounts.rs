use laravel::auth::{Auth, Authenticated, EmailVerification, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::User;

#[laravel::auth::page(login)]
pub async fn login_page() -> Page {
    inertia::render("Account", props! { mode => "login" })
}

pub async fn register_page() -> Page {
    inertia::render("Account", props! { mode => "register" })
}

pub async fn forgot_page() -> Page {
    inertia::render("Account", props! { mode => "forgot" })
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn login(auth: Auth<User>, Valid(input): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&input.email, &input.password).await?;
    if auth.user().await?.is_some_and(|user| user.status != "active") {
        auth.logout().await?;
        return Err(laravel::abort(403));
    }
    Ok(Redirect::intended(crate::http::handlers::publishing::dashboard, ()))
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, regex(r"\A[a-z0-9_]{3,30}\z"), unique(User::username))]
    username: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn register(auth: Auth<User>, Valid(input): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &input.name,
        username: &input.username,
        email: &input.email,
        password: &input.password,
    })
    .await?;
    auth.login(&user).await?;
    Ok(Redirect::to("/verify-email"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}

#[laravel::input]
#[validate(anyone)]
pub struct Forgot {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
}

pub async fn forgot(passwords: Passwords<User>, Valid(input): Valid<Forgot>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&input.email).await?;
    Ok(Redirect::back().with(
        "status",
        "If the address has an account, a reset link will arrive by email.",
    ))
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn reset_page(Params(token): Params<String>, Query(link): Query<ResetLink>) -> Page {
    inertia::render("Account", props! { mode => "reset", token, email => link.email })
}

#[laravel::input]
#[validate(anyone)]
pub struct Reset {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn reset(passwords: Passwords<User>, Valid(input): Valid<Reset>) -> laravel::Result<Redirect> {
    passwords.reset(&input.email, &input.token, &input.password).await?;
    Ok(Redirect::to("/login").with("status", "Your password has been reset."))
}

#[laravel::auth::page(verification_notice)]
pub async fn verification_page(user: Authenticated<User>) -> Page {
    inertia::render("Account", props! { mode => "verify", email => &user.email })
}

pub async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.send_link(&user).await?;
    Ok(Redirect::back().with("status", "Verification email requested."))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;
    Ok(Redirect::to("/dashboard"))
}

pub async fn profile(user: Authenticated<User>) -> Page {
    inertia::render(
        "Account",
        props! { mode => "profile", name => &user.name, bio => &user.bio, email => &user.email, verified => user.email_verified_at.is_some() },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(1000))]
    bio: Option<String>,
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<Profile>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: &input.name,
        bio: input.bio.as_deref().unwrap_or_default()
    })
    .await?;
    Ok(Redirect::back().with("status", "Profile saved."))
}
