use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tab_transactions", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.big_integer("customer_tab_id");
            table.big_integer("order_id").nullable();
            table.big_integer("shift_id").nullable();
            table.enumeration("type", ["charge", "repayment"]);
            table.big_integer("amount_xaf");
            table
                .enumeration("payment_method", ["cash", "airtel_money", "moov_money", "card"])
                .nullable();
            table
                .foreign_id("recorded_by_user_id")
                .references("users")
                .restrict_on_delete();
            table.timestamp_tz("created_at").use_current();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table
                .foreign(["customer_tab_id", "establishment_id", "organization_id"])
                .references("customer_tabs", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("tab_transactions_tab_site_foreign");
            table
                .foreign(["order_id", "establishment_id", "organization_id"])
                .references("orders", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("tab_transactions_order_site_foreign");
            table
                .foreign(["shift_id", "establishment_id", "organization_id"])
                .references("shifts", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("tab_transactions_shift_site_foreign");
            table.index(["customer_tab_id", "created_at"]);
            table.index(["shift_id", "type"]);

            table.check("tab_transactions_amount_check", col("amount_xaf").gt(0));
        })
        .await?;

    // A charge comes from a bill; money paid back goes into an open till, by a known method.
    for statement in [
        "ALTER TABLE tab_transactions ADD CONSTRAINT tab_transactions_kind_check CHECK (
            (type = 'charge' AND order_id IS NOT NULL AND payment_method IS NULL)
            OR (type = 'repayment' AND order_id IS NULL AND payment_method IS NOT NULL AND shift_id IS NOT NULL)
        )",
        "CREATE TRIGGER tab_transactions_append_only
            BEFORE UPDATE OR DELETE ON tab_transactions
            FOR EACH ROW EXECUTE FUNCTION reject_append_only_change()",
        "CREATE TRIGGER tab_transactions_no_truncate
            BEFORE TRUNCATE ON tab_transactions
            FOR EACH STATEMENT EXECUTE FUNCTION reject_append_only_change()",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
