use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.big_integer("product_id");
            table
                .foreign_id("user_id")
                .references("users")
                .restrict_on_delete();
            table.enumeration(
                "type",
                ["purchase", "sale", "loss", "inventory_adjustment", "cancellation_restock"],
            );
            table.decimal("quantity_delta", 10, 2);
            table.text("reason").nullable();
            table.timestamp_tz("created_at").use_current();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table
                .foreign(["product_id", "establishment_id", "organization_id"])
                .references("products", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("stock_movements_product_site_foreign");
            table
                .index(["organization_id", "establishment_id", "created_at"])
                .name("stock_movements_site_created_at_index");
            table.index(["product_id", "created_at"]);

            table.check("stock_movements_quantity_delta_check", col("quantity_delta").ne(0));
        })
        .await?;

    tx.query(
        "CREATE TRIGGER stock_movements_append_only
        BEFORE UPDATE OR DELETE ON stock_movements
        FOR EACH ROW EXECUTE FUNCTION reject_append_only_change()",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE TRIGGER stock_movements_no_truncate
        BEFORE TRUNCATE ON stock_movements
        FOR EACH STATEMENT EXECUTE FUNCTION reject_append_only_change()",
    )
    .statement()
    .await?;

    Ok(())
}
