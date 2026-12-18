use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("platform_audit_logs", |table| {
            table.id();
            table
                .foreign_id("admin_id")
                .references("users")
                .restrict_on_delete();
            table
                .foreign_id("organization_id")
                .nullable()
                .constrained()
                .restrict_on_delete();
            table.string("action");
            table.jsonb("payload");
            table.timestamp_tz("created_at").use_current();

            table.index(["organization_id", "created_at"]);
        })
        .await?;

    // Shared by every append-only table (audit_logs and stock_movements in later phases).
    tx.query(
        "CREATE FUNCTION reject_append_only_change() RETURNS trigger
        LANGUAGE plpgsql AS $$
        BEGIN
            RAISE EXCEPTION 'La table % est en ajout uniquement', TG_TABLE_NAME
                USING ERRCODE = 'insufficient_privilege';
        END;
        $$",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE TRIGGER platform_audit_logs_append_only
        BEFORE UPDATE OR DELETE ON platform_audit_logs
        FOR EACH ROW EXECUTE FUNCTION reject_append_only_change()",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE TRIGGER platform_audit_logs_no_truncate
        BEFORE TRUNCATE ON platform_audit_logs
        FOR EACH STATEMENT EXECUTE FUNCTION reject_append_only_change()",
    )
    .statement()
    .await?;

    Ok(())
}
