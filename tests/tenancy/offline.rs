use laravel::str;
use laravel::testing::prelude::*;

use crate::fixtures::tenant;
use crate::pos::{bar, first_round, orders_of};

/// The till replays a bill queued offline with `fetch`, asking for JSON: it is recorded once,
/// however often the replay is repeated.
#[laravel::test]
async fn a_bill_queued_offline_is_recorded_once(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let url = format!("/establishments/{}/orders", b.establishment.id);
    let body = json!({
        "offline_client_id": str::uuid(),
        "table_id": b.table.id,
        "lines": [{ "product_id": b.regab.id, "quantity": 2 }],
    });

    for _ in 0..3 {
        app.post(&url)
            .acting_as(&b.server)
            .header("accept", "application/json")
            .json(body.clone())
            .await
            .assert_redirect();
    }

    let orders = orders_of(&b.establishment).await?;
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].table_id, Some(b.table.id));
    assert_eq!(orders[0].total_xaf, 3_000);

    Ok(())
}

/// What changed while the till was offline is checked at replay: a closed till or a table taken
/// meanwhile refuses the bill with a reason the till shows, and nothing is sold.
#[laravel::test]
async fn a_bill_replayed_too_late_is_refused_with_its_reason(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    first_round(&app, &b).await?;
    let url = format!("/establishments/{}/orders", b.establishment.id);
    let queued = |table_id: Option<i64>| {
        json!({
            "offline_client_id": str::uuid(),
            "table_id": table_id,
            "lines": [{ "product_id": b.regab.id, "quantity": 1 }],
        })
    };

    app.post(&url)
        .acting_as(&b.server)
        .header("accept", "application/json")
        .json(queued(Some(b.table.id)))
        .await
        .assert_status(422)
        .assert_json_path_where("errors", |errors: serde_json::Value| {
            errors.as_object().is_some_and(|e| !e.is_empty())
        });

    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({ "declared_cash_xaf": 10_000, "declared_mobile_money_xaf": 0, "declared_card_xaf": 0 }))
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&b.server)
        .header("accept", "application/json")
        .json(queued(None))
        .await
        .assert_status(422)
        .assert_json_path_where("errors.lines", |message: serde_json::Value| {
            message.to_string().contains("La caisse est fermée")
        });
    assert_eq!(orders_of(&b.establishment).await?.len(), 1);

    Ok(())
}
