use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.morphs("taskable");
            table.string("title");
            table.text("description").nullable();
            table.string("status").default("pending");
            table.string("priority").default("medium");
            table.date("due_date").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.index("status");
        })
        .await
}
