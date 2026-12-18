use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscription_payments", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("subscription_id");
            table.big_integer("amount_xaf");
            table.enumeration(
                "payment_method",
                ["airtel_money", "moov_money", "cash", "bank_transfer"],
            );
            table.text("reference").nullable();
            table
                .foreign_id("validated_by_admin_id")
                .references("users")
                .restrict_on_delete();
            table.timestamp_tz("paid_at");
            table.timestamp_tz("created_at").use_current();

            table
                .foreign(["subscription_id", "organization_id"])
                .references("subscriptions", ["id", "organization_id"])
                .restrict_on_delete();
            table.index(["organization_id", "paid_at"]);
            table.check("subscription_payments_amount_xaf_check", col("amount_xaf").gt(0));
        })
        .await
}
