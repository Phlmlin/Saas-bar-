use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.string("name");
            table.integer("sort_order").default(0);
            table.timestamps_tz();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            // Target of the products foreign key that keeps a product in its category's bar.
            table.unique(["id", "establishment_id", "organization_id"]);
            table.unique(["establishment_id", "name"]);
            table.index(["organization_id", "establishment_id", "sort_order"]);
        })
        .await
}
