use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("subscription_payments", |table| {
            table.uuid("idempotency_key").nullable();
        })
        .await?;

    tx.query(
        "UPDATE subscription_payments SET
            idempotency_key = gen_random_uuid(),
            reference = NULLIF(upper(btrim(reference)), '')",
    )
    .statement()
    .await?;

    tx.query(
        "ALTER TABLE subscription_payments
            ALTER COLUMN idempotency_key SET NOT NULL,
            ADD CONSTRAINT subscription_payments_idempotency_key_unique UNIQUE (idempotency_key),
            ADD CONSTRAINT subscription_payments_reference_normalized_check CHECK (
                reference IS NULL OR (reference <> '' AND reference = btrim(reference))
            )",
    )
    .statement()
    .await?;

    // Mobile money and bank references identify one transfer, so the same one can never pay twice.
    tx.query(
        "CREATE UNIQUE INDEX subscription_payments_method_reference_unique
            ON subscription_payments (payment_method, reference)
            WHERE reference IS NOT NULL",
    )
    .statement()
    .await?;

    Ok(())
}
