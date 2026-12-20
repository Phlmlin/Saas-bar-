use laravel::db::Transaction;

/// Lets an active super admin create an organization's initial owner account from `/admin`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE POLICY users_platform_insert_owner ON users FOR INSERT
            WITH CHECK (
                app_is_platform_admin()
                AND role = 'owner'
                AND organization_id IS NOT NULL
                AND establishment_id IS NULL
            )",
    )
    .statement()
    .await?;

    Ok(())
}
