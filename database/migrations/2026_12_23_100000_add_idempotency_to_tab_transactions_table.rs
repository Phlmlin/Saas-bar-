use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tab_transactions", |table| {
            table.uuid("idempotency_key").nullable();
        })
        .await?;

    // Repayments come from a form a cashier may send twice; charges are already guarded by the
    // lock on their bill, so only repayments carry a key. Rows written before the key existed
    // keep none.
    tx.query(
        "CREATE UNIQUE INDEX tab_transactions_organization_idempotency_key_unique
            ON tab_transactions (organization_id, idempotency_key)
            WHERE idempotency_key IS NOT NULL",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE tab_transactions ADD CONSTRAINT tab_transactions_idempotency_key_check
            CHECK (type = 'repayment' OR idempotency_key IS NULL)",
    )
    .statement()
    .await?;

    Ok(())
}
