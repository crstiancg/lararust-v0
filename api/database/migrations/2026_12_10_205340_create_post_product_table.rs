use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_product", |table| {
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("position").unsigned();
            table.string("note").nullable();

            table.unique(["post_id", "product_id"]);
        })
        .await
}
