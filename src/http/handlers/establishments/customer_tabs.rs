use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::tabs::{self, Details};
use crate::http::handlers::establishments::shifts::names_of;
use crate::models::{
    CustomerTab, CustomerTabPolicy, Establishment, Order, PaymentMethod, TabTransaction, TabTransactionType, User,
};

#[laravel::input]
#[validate(authorize(CustomerTabPolicy::create, route("establishment")))]
pub struct StoreCustomerTab {
    #[validate(
        required.message("Saisissez le nom du client."),
        max_length(100).message("Le nom ne peut pas dépasser 100 caractères.")
    )]
    pub customer_name: String,
    #[validate(max_length(30).message("Le téléphone ne peut pas dépasser 30 caractères."))]
    pub phone: Option<String>,
    #[validate(
        required.message("Fixez le plafond de l'ardoise."),
        min_value(0).message("Le plafond ne peut pas être négatif."),
        max_value(100_000_000).message("Le plafond est trop élevé."),
        invalid = "Le plafond est un nombre entier de FCFA."
    )]
    pub credit_limit_xaf: i64,
}

#[laravel::input]
#[validate(authorize(CustomerTabPolicy::update, route))]
pub struct UpdateCustomerTab {
    #[validate(
        required.message("Saisissez le nom du client."),
        max_length(100).message("Le nom ne peut pas dépasser 100 caractères.")
    )]
    pub customer_name: String,
    #[validate(max_length(30).message("Le téléphone ne peut pas dépasser 30 caractères."))]
    pub phone: Option<String>,
    #[validate(
        required.message("Fixez le plafond de l'ardoise."),
        min_value(0).message("Le plafond ne peut pas être négatif."),
        max_value(100_000_000).message("Le plafond est trop élevé."),
        invalid = "Le plafond est un nombre entier de FCFA."
    )]
    pub credit_limit_xaf: i64,
    pub is_active: bool,
}

/// One line of a tab's history, with the bill it came from or the method it was paid back by.
#[derive(Serialize)]
struct HistoryLine {
    id: i64,
    #[serde(rename = "type")]
    kind: TabTransactionType,
    amount_xaf: i64,
    payment_method: Option<PaymentMethod>,
    order_number: Option<String>,
    recorded_by: Option<String>,
    created_at: Timestamp,
}

/// The tabs of a site, those still owed first.
pub async fn index(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(CustomerTabPolicy::view_any, &establishment).await?;

    let tabs = CustomerTab::query()
        .filter(CustomerTab::establishment_id.eq(establishment.id))
        .order_by(CustomerTab::is_active.desc())
        .order_by(CustomerTab::current_balance_xaf.desc())
        .order_by(CustomerTab::customer_name.asc())
        .get()
        .await?;
    let can_create = user.authorize(CustomerTabPolicy::create, &establishment).await.is_ok();
    let outstanding_xaf: i64 = tabs.iter().map(|tab| tab.current_balance_xaf).sum();

    Ok(inertia::render(
        "CustomerTabs/Index",
        props! { establishment, tabs, can_create, outstanding_xaf },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    establishment: Establishment,
    Valid(input): Valid<StoreCustomerTab>,
) -> laravel::Result<Redirect> {
    let tab = tabs::open(
        &user,
        &establishment,
        Details {
            customer_name: input.customer_name,
            phone: input.phone,
            credit_limit_xaf: input.credit_limit_xaf,
        },
    )
    .await?;

    Ok(redirect!(show, &tab).with("status", format!("Ardoise de {} ouverte.", tab.customer_name)))
}

pub async fn show(user: Authenticated<User>, tab: CustomerTab) -> laravel::Result<Page> {
    user.authorize(CustomerTabPolicy::view, &tab).await?;

    let transactions = TabTransaction::query()
        .filter(TabTransaction::customer_tab_id.eq(tab.id))
        .order_by(TabTransaction::created_at.desc())
        .order_by(TabTransaction::id.desc())
        .limit(200)
        .get()
        .await?;
    let order_ids: Vec<i64> = transactions.iter().filter_map(|line| line.order_id).collect();
    let numbers: std::collections::HashMap<i64, String> = if order_ids.is_empty() {
        Default::default()
    } else {
        Order::query()
            .filter(Order::id.is_in(order_ids))
            .get()
            .await?
            .into_iter()
            .map(|order| (order.id, order.order_number))
            .collect()
    };
    let names = names_of(transactions.iter().map(|line| line.recorded_by_user_id).collect()).await?;
    let history: Vec<HistoryLine> = transactions
        .into_iter()
        .map(|line| HistoryLine {
            id: line.id,
            kind: line.kind,
            amount_xaf: line.amount_xaf,
            payment_method: line.payment_method,
            order_number: line.order_id.and_then(|id| numbers.get(&id).cloned()),
            recorded_by: names.get(&line.recorded_by_user_id).cloned(),
            created_at: line.created_at,
        })
        .collect();

    let can_update = user.authorize(CustomerTabPolicy::update, &tab).await.is_ok();
    let can_repay = user.authorize(CustomerTabPolicy::repay, &tab).await.is_ok();

    Ok(inertia::render(
        "CustomerTabs/Show",
        props! { tab, history, can_update, can_repay },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut tab: CustomerTab,
    Valid(input): Valid<UpdateCustomerTab>,
) -> laravel::Result<Redirect> {
    tabs::change(
        &user,
        &mut tab,
        Details {
            customer_name: input.customer_name,
            phone: input.phone,
            credit_limit_xaf: input.credit_limit_xaf,
        },
        input.is_active,
    )
    .await?;

    Ok(redirect!(show, &tab).with("status", "Ardoise mise à jour."))
}
