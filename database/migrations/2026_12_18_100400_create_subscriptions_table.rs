use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.foreign_id("plan_id").constrained().restrict_on_delete();
            table.enumeration("billing_cycle", ["monthly", "yearly"]);
            table.timestamp_tz("starts_at");
            table.timestamp_tz("ends_at");
            table.timestamp_tz("grace_ends_at");
            table
                .enumeration(
                    "status",
                    ["active", "grace_period", "expired", "cancelled"],
                )
                .default("active");
            table.timestamps_tz();

            table.unique(["id", "organization_id"]);
            table.index(["organization_id", "ends_at"]);
        })
        .await
}
