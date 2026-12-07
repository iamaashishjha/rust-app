use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE TABLE post_workflow_history (
        id bigserial PRIMARY KEY,
        post_id bigint NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
        actor_id bigint REFERENCES users(id),
        action text NOT NULL,
        previous_status text NOT NULL,
        status text NOT NULL,
        reason text,
        scheduled_at timestamptz,
        created_at timestamptz NOT NULL DEFAULT now()
    )").statement().await?;
    db::query!(tx,"CREATE INDEX workflow_history_post ON post_workflow_history(post_id,id DESC)").statement().await?;
    Ok(())
}
