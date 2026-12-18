use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.rename_column("password", "password_hash");
            table.drop_column("email_verified_at");
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table
                .foreign_id("organization_id")
                .nullable()
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id").nullable();
            table.string("phone").nullable();
            table.text("pin_hash").nullable();
            table.enumeration(
                "role",
                [
                    "super_admin",
                    "owner",
                    "manager",
                    "cashier",
                    "server",
                    "bar",
                    "kitchen",
                ],
            );
            table.boolean("is_active").default(true);

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            table.index(["organization_id", "establishment_id"]);
        })
        .await?;

    tx.query(
        "ALTER TABLE users
            ALTER COLUMN created_at TYPE timestamptz USING created_at AT TIME ZONE 'UTC',
            ALTER COLUMN updated_at TYPE timestamptz USING updated_at AT TIME ZONE 'UTC',
            ADD CONSTRAINT users_role_scope_check CHECK (
                CASE role
                    WHEN 'super_admin' THEN organization_id IS NULL AND establishment_id IS NULL
                    WHEN 'owner' THEN organization_id IS NOT NULL AND establishment_id IS NULL
                    ELSE organization_id IS NOT NULL AND establishment_id IS NOT NULL
                END
            ),
            ADD CONSTRAINT users_pin_hash_check CHECK (pin_hash IS NULL OR pin_hash LIKE '$%')",
    )
    .statement()
    .await?;

    Ok(())
}
