use laravel::db::Transaction;

/// A drink sold by the glass is stocked in glasses: a bottle received counts `doses_per_unit`
/// glasses, so every glass sold leaves the stock exact. Any other product keeps 1.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE products
            ADD COLUMN doses_per_unit INTEGER NOT NULL DEFAULT 1,
            ADD CONSTRAINT products_doses_per_unit_check CHECK (doses_per_unit BETWEEN 1 AND 1000)",
    )
    .statement()
    .await?;

    Ok(())
}
