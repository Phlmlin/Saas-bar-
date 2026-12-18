use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.string("owner_name");
            table.string("phone").nullable();
            table.string("email").nullable();
            table
                .enumeration(
                    "status",
                    ["trial", "active", "grace_period", "read_only", "suspended"],
                )
                .default("trial");
            table.integer("max_establishments").default(1);
            table.timestamps_tz();

            table.check(
                "organizations_max_establishments_check",
                col("max_establishments").ge(1),
            );
        })
        .await
}
