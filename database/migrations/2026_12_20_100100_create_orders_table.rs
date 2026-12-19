use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.big_integer("shift_id");
            table.big_integer("table_id").nullable();
            table
                .foreign_id("server_id")
                .references("users")
                .restrict_on_delete();
            table.text("order_number");
            table
                .enumeration("status", ["open", "sent", "ready", "served", "paid", "cancelled"])
                .default("open");
            table.big_integer("subtotal_xaf").default(0);
            table.big_integer("discount_xaf").default(0);
            table.big_integer("total_xaf").default(0);
            table.uuid("offline_client_id");
            table.timestamps_tz();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table
                .foreign(["shift_id", "establishment_id", "organization_id"])
                .references("shifts", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("orders_shift_site_foreign");
            table
                .foreign(["table_id", "establishment_id", "organization_id"])
                .references("tables", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("orders_table_site_foreign");
            // Target of the order lines and payments foreign keys that keep them in the same bar.
            table.unique(["id", "establishment_id", "organization_id"]);
            // A sale replayed by a slow network or a resynchronisation is the same sale.
            table
                .unique(["establishment_id", "offline_client_id"])
                .name("orders_establishment_offline_client_id_unique");
            table.unique(["shift_id", "order_number"]);
            table
                .index(["organization_id", "establishment_id", "created_at"])
                .name("orders_site_created_at_index");

            table.check("orders_subtotal_xaf_check", col("subtotal_xaf").ge(0));
            table.check("orders_discount_xaf_check", col("discount_xaf").ge(0));
            table.check("orders_total_xaf_check", col("total_xaf").ge(0));
        })
        .await?;

    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "ALTER TABLE orders ADD CONSTRAINT orders_total_matches_check
        CHECK (total_xaf = subtotal_xaf - discount_xaf)",
    // A table carries one bill at a time: new rounds go on the order already open there.
    "CREATE UNIQUE INDEX orders_one_unpaid_per_table
        ON orders (table_id) WHERE table_id IS NOT NULL AND status NOT IN ('paid', 'cancelled')",
];
