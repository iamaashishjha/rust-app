use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for sql in include_str!("publishing.sql").split(';').map(str::trim).filter(|sql| !sql.is_empty()) {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
