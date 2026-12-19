use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::actions::stock;

use crate::models::{
    Category, CustomerTab, Destination, Establishment, Organization, OrganizationStatus, Plan, Product, Role, Table,
    User,
};

/// Demo accounts for local development; every password is `password`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // `db:seed --force` skips the production prompt, so the weak demo passwords need their own lock.
    if !allows_demo_accounts(&laravel::config().app.env) {
        return Err(laravel::Error::msg(
            "Les comptes de démonstration ne sont créés qu'en environnement local ou de test.",
        ));
    }

    create!(User::factory().super_admin() {
        name: "Super Admin",
        email: "admin@example.com",
    })
    .await?;
    demo_plans().await?;

    let organization = create!(Organization::factory().status(OrganizationStatus::Active).max_establishments(3) {
        name: "Groupe Démo",
        owner_name: "Awa Démo",
    })
    .await?;
    let maquis = create!(Establishment::factory() {
        organization: &organization,
        name: "Le Maquis",
        city: "Libreville",
    })
    .await?;
    create!(Establishment::factory() {
        organization: &organization,
        name: "Bar de la Plage",
        city: "Port-Gentil",
    })
    .await?;

    create!(User::factory().owner_of(&organization) {
        name: "Awa Démo",
        email: "owner@example.com",
    })
    .await?;
    let manager = create!(User::factory().working_at(&maquis, Role::Manager) {
        name: "Paul Gérant",
        email: "manager@example.com",
        // Demo PIN for the till's manager approvals.
        pin_hash: Some(laravel::hash::make("1234").await?),
    })
    .await?;
    create!(User::factory().working_at(&maquis, Role::Cashier) {
        name: "Inès Caisse",
        email: "cashier@example.com",
    })
    .await?;
    create!(User::factory().working_at(&maquis, Role::Bar) {
        name: "Marc Bar",
        email: "bar@example.com",
    })
    .await?;
    create!(User::factory().working_at(&maquis, Role::Kitchen) {
        name: "Léa Cuisine",
        email: "kitchen@example.com",
    })
    .await?;

    demo_catalog(&maquis).await?;
    demo_stock(&maquis, &manager).await?;
    demo_floor_plan(&maquis).await?;
    demo_tabs(&maquis).await
}

/// The plans the super admin can sell, so the payment validation form has choices.
async fn demo_plans() -> laravel::Result<()> {
    let plans = [
        ("Solo", "solo", 15_000_i64, 150_000_i64, 1),
        ("Multi-Bars", "multi-bars", 35_000, 350_000, 3),
        ("Groupe", "groupe", 75_000, 750_000, 10),
    ];
    for (name, slug, price_monthly_xaf, price_yearly_xaf, max_establishments) in plans {
        create!(Plan {
            name,
            slug,
            price_monthly_xaf,
            price_yearly_xaf,
            max_establishments,
        })
        .await?;
    }

    Ok(())
}

/// A few products of a typical maquis, with whole FCFA prices.
async fn demo_catalog(establishment: &Establishment) -> laravel::Result<()> {
    let sections = [
        (
            "Bières",
            Destination::Bar,
            "bouteille",
            &[
                ("Régab 65 cl", 1_000_i64, 650_i64, 12),
                ("Castel 65 cl", 1_000, 650, 12),
                ("33 Export", 1_200, 800, 24),
            ][..],
        ),
        (
            "Boissons sans alcool",
            Destination::Bar,
            "bouteille",
            &[("Coca-Cola 33 cl", 700, 400, 24), ("Eau minérale 1,5 l", 600, 300, 6)][..],
        ),
        (
            "Grillades",
            Destination::Kitchen,
            "plat",
            &[("Poulet braisé", 4_500, 2_500, 1), ("Poisson braisé", 6_000, 3_500, 1)][..],
        ),
    ];

    for (sort_order, (name, destination, stock_unit, products)) in (1_i32..).zip(sections) {
        let category = create!(Category {
            organization_id: establishment.organization_id,
            establishment_id: establishment.id,
            name,
            sort_order,
        })
        .await?;

        for &(name, sale_price_xaf, cost_price_xaf, pack_size) in products {
            // Drinks warn below two cases; dishes are cooked to order and not watched.
            let alert_threshold = if stock_unit == "bouteille" {
                Decimal::from(pack_size * 2)
            } else {
                Decimal::from(0)
            };
            create!(Product {
                organization_id: establishment.organization_id,
                establishment_id: establishment.id,
                category_id: category.id,
                name,
                sale_price_xaf,
                cost_price_xaf,
                destination,
                stock_unit,
                pack_size,
                alert_threshold,
            })
            .await?;
        }
    }

    Ok(())
}

/// A first delivery of drinks, then a broken bottle, so the stock pages have something to show.
async fn demo_stock(establishment: &Establishment, manager: &User) -> laravel::Result<()> {
    let deliveries = [
        ("Régab 65 cl", 4),
        ("Castel 65 cl", 2),
        ("33 Export", 1),
        ("Coca-Cola 33 cl", 1),
        ("Eau minérale 1,5 l", 3),
    ];
    for (name, packs) in deliveries {
        let product = demo_product(establishment, name).await?;
        stock::purchase(
            manager,
            establishment,
            product.id,
            packs,
            Decimal::from(0),
            Some("Livraison fournisseur".to_owned()),
        )
        .await?;
    }

    let castel = demo_product(establishment, "Castel 65 cl").await?;
    stock::lose(
        manager,
        establishment,
        castel.id,
        Decimal::from(1),
        "Bouteille cassée au service".to_owned(),
    )
    .await?;

    Ok(())
}

/// The floor plan of a maquis: an inside room, a terrace and two VIP tables.
async fn demo_floor_plan(establishment: &Establishment) -> laravel::Result<()> {
    let zones = [
        (
            "Salle",
            (1..=6).map(|number| format!("Table {number}")).collect::<Vec<_>>(),
            4,
        ),
        (
            "Terrasse",
            (7..=10).map(|number| format!("Table {number}")).collect(),
            6,
        ),
        ("VIP", vec!["VIP 1".to_owned(), "VIP 2".to_owned()], 8),
    ];

    for (zone, names, capacity) in zones {
        for name in names {
            create!(Table {
                organization_id: establishment.organization_id,
                establishment_id: establishment.id,
                name,
                zone,
                capacity: Some(capacity),
            })
            .await?;
        }
    }

    Ok(())
}

/// Two regulars with a tab and no debt yet, so the till can put a bill on one.
async fn demo_tabs(establishment: &Establishment) -> laravel::Result<()> {
    for (customer_name, phone, credit_limit_xaf) in [
        ("Paul Mba", Some("077 12 34 56"), 30_000_i64),
        ("Mireille Ondo", None, 15_000),
    ] {
        create!(CustomerTab {
            organization_id: establishment.organization_id,
            establishment_id: establishment.id,
            customer_name,
            phone: phone.map(str::to_owned),
            credit_limit_xaf,
        })
        .await?;
    }

    Ok(())
}

async fn demo_product(establishment: &Establishment, name: &str) -> laravel::Result<Product> {
    Product::query()
        .filter(Product::establishment_id.eq(establishment.id))
        .filter(Product::name.eq(name))
        .first_or_fail()
        .await
}

pub fn allows_demo_accounts(environment: &Environment) -> bool {
    matches!(environment, Environment::Local | Environment::Testing)
}
