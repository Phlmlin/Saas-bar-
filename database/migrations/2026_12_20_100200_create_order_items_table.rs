use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.big_integer("order_id");
            table.big_integer("product_id");
            table.integer("quantity");
            table.big_integer("unit_price_xaf");
            table.big_integer("total_xaf");
            table
                .enumeration("prep_status", ["pending", "preparing", "ready", "served", "cancelled"])
                .default("pending");
            table
                .foreign_id("cancelled_by_user_id")
                .nullable()
                .references("users")
                .restrict_on_delete();
            table
                .foreign_id("approved_by_manager_id")
                .nullable()
                .references("users")
                .restrict_on_delete();
            table.text("cancellation_reason").nullable();
            table.timestamps_tz();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table
                .foreign(["order_id", "establishment_id", "organization_id"])
                .references("orders", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("order_items_order_site_foreign");
            table
                .foreign(["product_id", "establishment_id", "organization_id"])
                .references("products", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("order_items_product_site_foreign");
            table.index(["order_id"]);
            table
                .index(["establishment_id", "prep_status", "created_at"])
                .name("order_items_site_prep_status_index");

            table.check("order_items_quantity_check", col("quantity").ge(1));
            table.check("order_items_unit_price_xaf_check", col("unit_price_xaf").ge(0));
        })
        .await?;

    tx.query(
        "ALTER TABLE order_items ADD CONSTRAINT order_items_total_matches_check
            CHECK (total_xaf = quantity * unit_price_xaf)",
    )
    .statement()
    .await?;

    Ok(())
}
