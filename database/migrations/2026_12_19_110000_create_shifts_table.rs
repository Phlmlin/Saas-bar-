use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shifts", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .constrained()
                .restrict_on_delete();
            table.big_integer("establishment_id");
            table
                .foreign_id("user_id")
                .references("users")
                .restrict_on_delete();
            table.enumeration("status", ["open", "closed"]).default("open");
            table.big_integer("opening_float_xaf");
            table.big_integer("declared_cash_xaf").nullable();
            table.big_integer("declared_mobile_money_xaf").nullable();
            table.big_integer("declared_card_xaf").nullable();
            table.big_integer("expected_cash_xaf").nullable();
            table.big_integer("expected_mobile_money_xaf").nullable();
            table.big_integer("expected_card_xaf").nullable();
            table.big_integer("discrepancy_xaf").nullable();
            table.text("closing_note").nullable();
            table.timestamp_tz("opened_at").use_current();
            table.timestamp_tz("closed_at").nullable();

            table
                .foreign(["establishment_id", "organization_id"])
                .references("establishments", ["id", "organization_id"])
                .restrict_on_delete();
            // Target of the orders and payments foreign keys that keep a sale in its own till.
            table.unique(["id", "establishment_id", "organization_id"]);
            table.index(["organization_id", "establishment_id", "opened_at"]);

            table.check("shifts_opening_float_check", col("opening_float_xaf").ge(0));
        })
        .await?;

    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    // An open till carries no count and no expected amount; a closed one carries all of them.
    "ALTER TABLE shifts ADD CONSTRAINT shifts_closing_check CHECK (
        (status = 'open'
            AND declared_cash_xaf IS NULL AND declared_mobile_money_xaf IS NULL
            AND declared_card_xaf IS NULL AND expected_cash_xaf IS NULL
            AND expected_mobile_money_xaf IS NULL AND expected_card_xaf IS NULL
            AND discrepancy_xaf IS NULL AND closing_note IS NULL AND closed_at IS NULL)
        OR (status = 'closed'
            AND declared_cash_xaf >= 0 AND declared_mobile_money_xaf >= 0
            AND declared_card_xaf >= 0 AND expected_cash_xaf >= 0
            AND expected_mobile_money_xaf >= 0 AND expected_card_xaf >= 0
            AND discrepancy_xaf IS NOT NULL AND closed_at IS NOT NULL)
    )",
    // One till per site: every sale of the site lands in the shift that is open.
    "CREATE UNIQUE INDEX shifts_one_open_per_establishment
        ON shifts (establishment_id) WHERE status = 'open'",
    // A closed shift is the record of a blind count: nobody may change it afterwards.
    "CREATE FUNCTION reject_closed_shift_change() RETURNS trigger
        LANGUAGE plpgsql AS $$
        BEGIN
            RAISE EXCEPTION 'shift % is closed and cannot be changed', OLD.id
                USING ERRCODE = 'insufficient_privilege';
        END
        $$",
    "CREATE TRIGGER shifts_closed_are_final
        BEFORE UPDATE OR DELETE ON shifts
        FOR EACH ROW WHEN (OLD.status = 'closed')
        EXECUTE FUNCTION reject_closed_shift_change()",
];
