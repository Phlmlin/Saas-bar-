use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customer_tabs", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.string("customer_name");
            table.string("phone").nullable();
            table.big_integer("credit_limit_xaf");
            table.big_integer("current_balance_xaf").default(0);
            table.boolean("is_active").default(true);
            table.timestamps_tz();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table.unique(["id", "establishment_id", "organization_id"]);
            table.index(["establishment_id", "customer_name"]);

            table.check("customer_tabs_credit_limit_check", col("credit_limit_xaf").ge(0));
            table.check("customer_tabs_balance_check", col("current_balance_xaf").ge(0));
            table.check("customer_tabs_name_check", col("customer_name").ne(""));
        })
        .await?;

    Ok(())
}
