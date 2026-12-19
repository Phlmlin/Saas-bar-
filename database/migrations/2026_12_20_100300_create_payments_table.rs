use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payments", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table.big_integer("order_id");
            table.big_integer("shift_id");
            table
                .foreign_id("recorded_by_user_id")
                .references("users")
                .restrict_on_delete();
            table.enumeration("method", ["cash", "airtel_money", "moov_money", "card", "tab"]);
            table.big_integer("amount_xaf");
            table.text("reference").nullable();
            table.timestamp_tz("created_at").use_current();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table
                .foreign(["order_id", "establishment_id", "organization_id"])
                .references("orders", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("payments_order_site_foreign");
            table
                .foreign(["shift_id", "establishment_id", "organization_id"])
                .references("shifts", ["id", "establishment_id", "organization_id"])
                .restrict_on_delete()
                .name("payments_shift_site_foreign");
            table.index(["shift_id", "method"]);
            table.index(["order_id"]);

            table.check("payments_amount_xaf_check", col("amount_xaf").gt(0));
        })
        .await?;

    // A recorded payment is part of the till's history: it is never edited nor removed.
    for statement in [
        "CREATE TRIGGER payments_append_only
            BEFORE UPDATE OR DELETE ON payments
            FOR EACH ROW EXECUTE FUNCTION reject_append_only_change()",
        "CREATE TRIGGER payments_no_truncate
            BEFORE TRUNCATE ON payments
            FOR EACH STATEMENT EXECUTE FUNCTION reject_append_only_change()",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
