use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE TABLE favorite_authors (
        user_id bigint REFERENCES users(id) ON DELETE CASCADE,
        author_id bigint REFERENCES users(id) ON DELETE CASCADE,
        created_at timestamptz NOT NULL DEFAULT now(),
        PRIMARY KEY(user_id,author_id),
        CHECK (user_id<>author_id)
    )").statement().await?;
    Ok(())
}
