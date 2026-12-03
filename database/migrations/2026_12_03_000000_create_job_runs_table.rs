use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("job_runs", |table| {
            table.id();
            table.timestamp("dispatched_at");
            table.timestamps();
        })
        .await
}
