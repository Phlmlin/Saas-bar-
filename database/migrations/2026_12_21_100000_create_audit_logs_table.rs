use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id").nullable();
            table
                .foreign_id("user_id")
                .references("users")
                .restrict_on_delete();
            table
                .foreign_id("approved_by_user_id")
                .nullable()
                .references("users")
                .restrict_on_delete();
            table.text("action");
            table.text("entity_type");
            table.big_integer("entity_id");
            table.big_integer("amount_xaf").nullable();
            table.jsonb("before_data").nullable();
            table.jsonb("after_data").nullable();
            table.text("reason").nullable();
            table.timestamp_tz("created_at").use_current();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table.index(["organization_id", "created_at"]);
            table.index(["establishment_id", "created_at"]);
            table.index(["entity_type", "entity_id"]);
        })
        .await?;

    // The anti-theft journal is evidence: nothing in it is ever edited nor removed.
    for statement in [
        "CREATE TRIGGER audit_logs_append_only
            BEFORE UPDATE OR DELETE ON audit_logs
            FOR EACH ROW EXECUTE FUNCTION reject_append_only_change()",
        "CREATE TRIGGER audit_logs_no_truncate
            BEFORE TRUNCATE ON audit_logs
            FOR EACH STATEMENT EXECUTE FUNCTION reject_append_only_change()",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
