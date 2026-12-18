use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("promo_codes", |table| {
            table.id();
            table.string("code").unique();
            table.integer("discount_percent").nullable();
            table.integer("free_months").nullable();
            table.integer("max_uses").nullable();
            table.integer("current_uses").default(0);
            table.timestamp_tz("expires_at").nullable();
            table.boolean("is_active").default(true);

            table.check(
                "promo_codes_discount_percent_check",
                col("discount_percent").between(1, 100),
            );
            table.check("promo_codes_free_months_check", col("free_months").ge(1));
            table.check("promo_codes_current_uses_check", col("current_uses").ge(0));
        })
        .await
}
