use laravel::console::{Console, command};
use laravel::db;
use laravel::model::update;

use crate::models::User;

/// Promote a verified account when the installation has no active administrator.
#[command("publishing:first-admin")]
async fn first_admin(email: String, console: &mut Console) -> laravel::Result<()> {
    let email = email.trim().to_ascii_lowercase();
    let user = db::transaction(async |tx| {
        db::query!(tx, "SELECT name FROM roles WHERE name='admin' FOR UPDATE")
            .scalar::<String>()
            .await?;
        if db::query!(
            tx,
            "SELECT id FROM users WHERE role='admin' AND status='active' LIMIT 1"
        )
        .scalar::<i64>()
        .await?
        .is_some()
        {
            return Err(laravel::Error::msg("An active administrator already exists."));
        }
        let mut user = User::query()
            .filter(User::email.eq(&email) & User::status.eq("active") & User::email_verified_at.is_not_null())
            .first_or_fail()
            .await?;
        let previous = user.role.clone();
        update!(user { role: "admin" }).await?;
        let id = user.id;
        db::query!(
            tx,
            "INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
            VALUES({id},'user',{id},'bootstrap','First administrator promoted by a CLI operator',
                   jsonb_build_object('role',{previous}::text),jsonb_build_object('role','admin'::text))"
        )
        .insert()
        .await?;
        Ok(user)
    })
    .await?;
    console.success(format!("Administrator access enabled for {}.", user.email));
    Ok(())
}
