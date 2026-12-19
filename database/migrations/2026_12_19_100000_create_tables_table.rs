use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tables", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.string("name");
            table.string("zone");
            table.integer("capacity").nullable();
            table
                .enumeration("status", ["free", "occupied", "bill_requested"])
                .default("free");
            table.timestamps_tz();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            // Target of the orders foreign key that keeps an order on a table of its own bar.
            table.unique(["id", "establishment_id", "organization_id"]);
            table.index(["organization_id", "establishment_id", "zone"]);

            table.check("tables_capacity_check", col("capacity").ge(1));
            table.check("tables_name_check", col("name").ne(""));
            table.check("tables_zone_check", col("zone").ne(""));
        })
        .await?;

    // Two « Table 1 » on one site would make orders ambiguous, whatever the letter case.
    tx.query(
        "CREATE UNIQUE INDEX tables_establishment_name_unique
            ON tables (establishment_id, lower(name))",
    )
    .statement()
    .await?;

    Ok(())
}
