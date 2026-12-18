use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("plans", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.big_integer("price_monthly_xaf");
            table.big_integer("price_yearly_xaf");
            table.integer("max_establishments");
            table.boolean("is_active").default(true);
            table.timestamps_tz();

            table.check("plans_price_monthly_xaf_check", col("price_monthly_xaf").ge(0));
            table.check("plans_price_yearly_xaf_check", col("price_yearly_xaf").ge(0));
            table.check("plans_max_establishments_check", col("max_establishments").ge(1));
        })
        .await
}
