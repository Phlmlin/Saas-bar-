//! Customer tabs: regulars who drink on credit up to a limit the manager sets. A bill put on a tab
//! raises its balance, money paid back lowers it and goes into the open till. The limit is
//! enforced here, under a lock on the tab; only a manager's PIN lets a bill go beyond it.

use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit::{self, Entry};
use crate::actions::shifts;
use crate::events::SupervisionUpdated;
use crate::models::{
    CustomerTab, Establishment, Order, PaymentMethod, Shift, TabTransaction, TabTransactionType, User,
};

/// What the manager fills in on a tab.
pub struct Details {
    pub customer_name: String,
    pub phone: Option<String>,
    pub credit_limit_xaf: i64,
}

pub async fn open(user: &User, establishment: &Establishment, details: Details) -> laravel::Result<CustomerTab> {
    let tab = create!(CustomerTab {
        organization_id: establishment.organization_id,
        establishment_id: establishment.id,
        customer_name: details.customer_name,
        phone: blank_to_none(details.phone),
        credit_limit_xaf: details.credit_limit_xaf,
    })
    .await?;
    audit::record(
        user,
        Entry {
            organization_id: tab.organization_id,
            establishment_id: Some(tab.establishment_id),
            approved_by: None,
            action: "customer_tab.opened",
            entity_type: "customer_tab",
            entity_id: tab.id,
            amount_xaf: Some(tab.credit_limit_xaf),
            before: None,
            after: Some(json!({ "credit_limit_xaf": tab.credit_limit_xaf })),
            reason: None,
        },
    )
    .await?;

    Ok(tab)
}

/// Changes a tab's details. A new limit is journaled, since raising it is how credit is granted.
pub async fn change(user: &User, tab: &mut CustomerTab, details: Details, is_active: bool) -> laravel::Result<()> {
    db::transaction(async |_| {
        *tab = locked_tab(tab.id).await?;
        let previous_limit = tab.credit_limit_xaf;
        update!(tab {
            customer_name: details.customer_name,
            phone: blank_to_none(details.phone),
            credit_limit_xaf: details.credit_limit_xaf,
            is_active,
        })
        .await?;

        if previous_limit != tab.credit_limit_xaf {
            audit::record(
                user,
                Entry {
                    organization_id: tab.organization_id,
                    establishment_id: Some(tab.establishment_id),
                    approved_by: None,
                    action: "customer_tab.limit_changed",
                    entity_type: "customer_tab",
                    entity_id: tab.id,
                    amount_xaf: Some(tab.credit_limit_xaf),
                    before: Some(json!({ "credit_limit_xaf": previous_limit })),
                    after: Some(json!({ "credit_limit_xaf": tab.credit_limit_xaf })),
                    reason: None,
                },
            )
            .await?;
        }
        Ok(())
    })
    .await
}

/// Puts `amount_xaf` of a bill on a tab, inside the settlement's transaction. Beyond the limit
/// the charge needs `approved_by`, a manager whose PIN was already checked, and is journaled.
pub(crate) async fn charge(
    user: &User,
    order: &Order,
    shift: &Shift,
    customer_tab_id: i64,
    amount_xaf: i64,
    approved_by: Option<i64>,
) -> laravel::Result<()> {
    let tab = CustomerTab::query()
        .filter(CustomerTab::id.eq(customer_tab_id))
        .filter(CustomerTab::establishment_id.eq(order.establishment_id))
        .lock_for_update()
        .first()
        .await?;
    let Some(mut tab) = tab else {
        invalid!(payments => "Choisissez une ardoise de cet établissement.");
    };
    if !tab.is_active {
        invalid!(payments => format!("L'ardoise de {} est fermée.", tab.customer_name));
    }

    let balance_xaf = tab.current_balance_xaf + amount_xaf;
    let over_limit = balance_xaf > tab.credit_limit_xaf;
    if over_limit && approved_by.is_none() {
        invalid!(payments => format!(
            "Plafond dépassé : l'ardoise de {} passerait à {balance_xaf} FCFA pour un plafond de {} FCFA. \
             La validation d'un gérant est requise.",
            tab.customer_name, tab.credit_limit_xaf
        ));
    }

    create!(TabTransaction {
        organization_id: tab.organization_id,
        establishment_id: tab.establishment_id,
        customer_tab_id: tab.id,
        order_id: Some(order.id),
        shift_id: Some(shift.id),
        kind: TabTransactionType::Charge,
        amount_xaf,
        payment_method: None,
        recorded_by_user_id: user.id,
    })
    .await?;
    let previous_xaf = tab.current_balance_xaf;
    update!(tab {
        current_balance_xaf: balance_xaf
    })
    .await?;

    if over_limit {
        audit::record(
            user,
            Entry {
                organization_id: tab.organization_id,
                establishment_id: Some(tab.establishment_id),
                approved_by,
                action: "tab.limit_override",
                entity_type: "customer_tab",
                entity_id: tab.id,
                amount_xaf: Some(amount_xaf),
                before: Some(json!({ "current_balance_xaf": previous_xaf, "credit_limit_xaf": tab.credit_limit_xaf })),
                after: Some(json!({ "current_balance_xaf": balance_xaf, "order_id": order.id })),
                reason: None,
            },
        )
        .await?;
    }

    Ok(())
}

/// Records money paid back on a tab. It goes into the open till, so the blind closing expects it
/// under its method; nobody can pay back more than is owed.
pub async fn repay(
    user: &User,
    tab: &mut CustomerTab,
    method: PaymentMethod,
    amount_xaf: i64,
) -> laravel::Result<TabTransaction> {
    if method == PaymentMethod::Tab {
        invalid!(payment_method => "Un remboursement se fait en espèces, mobile money ou carte.");
    }
    if amount_xaf <= 0 {
        invalid!(amount_xaf => "Le montant remboursé doit être positif.");
    }

    let repayment = db::transaction(async |_| {
        // Same lock as sales and the closing: a repayment lands in this shift or waits for it.
        let Some(shift) = shifts::locked_open_shift_of(tab.establishment_id).await? else {
            invalid!(amount_xaf => "La caisse est fermée : ouvrez-la avant d'encaisser un remboursement.");
        };
        *tab = locked_tab(tab.id).await?;
        if amount_xaf > tab.current_balance_xaf {
            invalid!(amount_xaf => format!(
                "Le remboursement dépasse le solde dû ({} FCFA).",
                tab.current_balance_xaf
            ));
        }

        let repayment = create!(TabTransaction {
            organization_id: tab.organization_id,
            establishment_id: tab.establishment_id,
            customer_tab_id: tab.id,
            order_id: None,
            shift_id: Some(shift.id),
            kind: TabTransactionType::Repayment,
            amount_xaf,
            payment_method: Some(method),
            recorded_by_user_id: user.id,
        })
        .await?;
        let current_balance_xaf = tab.current_balance_xaf - amount_xaf;
        update!(tab { current_balance_xaf }).await?;

        Ok(repayment)
    })
    .await?;

    SupervisionUpdated {
        organization_id: tab.organization_id,
    }
    .dispatch()
    .await?;

    Ok(repayment)
}

/// Money paid back on tabs during a shift, by method.
pub async fn repayments_of(shift: &Shift) -> laravel::Result<Vec<TabTransaction>> {
    TabTransaction::query()
        .filter(TabTransaction::shift_id.eq(shift.id))
        .filter(TabTransaction::kind.eq(TabTransactionType::Repayment))
        .get()
        .await
}

async fn locked_tab(id: i64) -> laravel::Result<CustomerTab> {
    CustomerTab::query()
        .filter(CustomerTab::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}
