use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for statement in include_str!("community.sql").split(';').map(str::trim).filter(|sql| !sql.is_empty()) {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
