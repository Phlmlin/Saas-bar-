use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("establishments", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.string("name");
            table.string("city").nullable();
            table.string("address").nullable();
            table.string("phone").nullable();
            table.string("currency").length(3).default("XAF");
            table.boolean("is_active").default(true);
            table.timestamps_tz();

            // Target of the composite foreign keys that pin local rows to their tenant.
            table.unique(["id", "organization_id"]);
        })
        .await
}
