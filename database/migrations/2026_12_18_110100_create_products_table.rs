use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.big_integer("category_id");
            table.string("name");
            table.text("sku").nullable();
            table.big_integer("sale_price_xaf");
            table.big_integer("cost_price_xaf").default(0);
            table.enumeration("destination", ["bar", "kitchen", "none"]);
            table.text("stock_unit");
            table.integer("pack_size").default(1);
            table.decimal("stock_quantity", 10, 2).default(0);
            table.decimal("alert_threshold", 10, 2).default(0);
            table.boolean("is_active").default(true);
            table.timestamps_tz();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table
                .foreign(["category_id", "establishment_id", "organization_id"])
                .references("categories", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete();
            // Target of the order and stock foreign keys that keep their product in the same bar.
            table.unique(["id", "establishment_id", "organization_id"]);
            table.index(["organization_id", "establishment_id", "category_id"]);

            table.check("products_sale_price_xaf_check", col("sale_price_xaf").ge(0));
            table.check("products_cost_price_xaf_check", col("cost_price_xaf").ge(0));
            table.check("products_pack_size_check", col("pack_size").ge(1));
            table.check("products_alert_threshold_check", col("alert_threshold").ge(0));
        })
        .await?;

    tx.query(
        "ALTER TABLE products ADD CONSTRAINT products_sku_normalized_check CHECK (
            sku IS NULL OR (sku <> '' AND sku = upper(btrim(sku)))
        )",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE UNIQUE INDEX products_establishment_sku_unique
            ON products (establishment_id, sku)
            WHERE sku IS NOT NULL",
    )
    .statement()
    .await?;

    Ok(())
}
