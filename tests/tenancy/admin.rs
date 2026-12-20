use app::models::{Organization, OrganizationStatus, Plan, PlatformAuditLog, Role, Subscription, SubscriptionPayment};
use app::testing::as_owner;
use laravel::db;
use laravel::model::create;
use laravel::str::{self, Uuid};
use laravel::testing::prelude::*;

use crate::fixtures::{plan, staff, super_admin, tenant, tenant_with_status};

#[laravel::test]
async fn tenant_users_cannot_reach_the_admin_space(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    for user in [&a.owner, &manager] {
        app.get("/admin/organizations").acting_as(user).await.assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn the_super_admin_lists_every_organization(app: Application) -> laravel::Result<()> {
    tenant().await?;
    tenant().await?;
    let admin = super_admin().await?;

    app.get("/admin/organizations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Organizations/Index")
        .has_count("organizations", 2);

    Ok(())
}

#[laravel::test]
async fn the_super_admin_reactivates_a_read_only_organization(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = as_owner(async || {
        create!(Plan::factory() {
            name: "Multi-Bars",
            slug: "multi-bars",
            max_establishments: 5,
        })
        .await
    })
    .await?;

    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&admin)
        .json(json!({
            "idempotency_key": str::uuid(),
            "plan_id": plan.id,
            "billing_cycle": "monthly",
            "amount_xaf": 45000,
            "payment_method": "airtel_money",
            "reference": "  am-2026-0042 ",
        }))
        .await
        .assert_redirect();

    as_owner(async || {
        let organization = Organization::find_or_fail(a.organization.id).await?;
        assert_eq!(organization.status, OrganizationStatus::Active);
        assert_eq!(organization.max_establishments, 5);

        let subscription = Subscription::query()
            .filter(Subscription::organization_id.eq(a.organization.id))
            .first_or_fail()
            .await?;
        assert_eq!(subscription.plan_id, plan.id);
        assert!(subscription.grace_ends_at > subscription.ends_at);

        let payment = SubscriptionPayment::query()
            .filter(SubscriptionPayment::subscription_id.eq(subscription.id))
            .first_or_fail()
            .await?;
        assert_eq!(payment.amount_xaf, 45_000);
        assert_eq!(payment.reference.as_deref(), Some("AM-2026-0042"));
        assert_eq!(payment.validated_by_admin_id, admin.id);

        let log = PlatformAuditLog::query()
            .filter(PlatformAuditLog::organization_id.eq(a.organization.id))
            .first_or_fail()
            .await?;
        assert_eq!(log.admin_id, admin.id);
        assert_eq!(log.action, "subscription.activated");
        assert_eq!(log.payload["amount_xaf"], 45_000);

        Ok(())
    })
    .await?;

    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "De nouveau ouvert", "is_active": true }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_tenant_cannot_activate_its_own_subscription(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let plan = plan().await?;

    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&a.owner)
        .json(json!({
            "idempotency_key": str::uuid(),
            "plan_id": plan.id,
            "billing_cycle": "yearly",
            "amount_xaf": 1,
            "payment_method": "cash",
        }))
        .await
        .assert_forbidden();

    as_owner(async || {
        app.assert_database_empty("subscriptions").await;
        Ok(())
    })
    .await?;
    as_owner(async || {
        app.assert_database_empty("platform_audit_logs").await;
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn staff_cannot_validate_a_payment(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let plan = plan().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    for user in [&a.owner, &manager, &cashier] {
        app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
            .acting_as(user)
            .json(payment(str::uuid(), &plan, "AM-1"))
            .await
            .assert_forbidden();
    }

    as_owner(async || {
        app.assert_database_empty("subscription_payments").await;
        Ok(())
    })
    .await?;
    as_owner(async || {
        app.assert_database_empty("subscriptions").await;
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn sending_the_same_validation_twice_records_one_payment(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let key = str::uuid();
    let url = format!("/admin/organizations/{}/subscriptions", a.organization.id);

    app.post(&url)
        .acting_as(&admin)
        .json(payment(key, &plan, "AM-7"))
        .await
        .assert_redirect();
    let first = only_subscription(&a.organization).await?;

    app.post(&url)
        .acting_as(&admin)
        .json(payment(key, &plan, "am-7 "))
        .await
        .assert_redirect();

    assert_eq!(only_subscription(&a.organization).await?.ends_at, first.ends_at);
    as_owner(async || {
        assert_eq!(SubscriptionPayment::query().count().await?, 1);
        Ok(())
    })
    .await?;
    as_owner(async || {
        assert_eq!(PlatformAuditLog::query().count().await?, 1);
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn concurrent_validations_with_one_key_record_one_payment(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let key = str::uuid();
    let url = format!("/admin/organizations/{}/subscriptions", a.organization.id);

    let (first, second) = tokio::join!(
        app.post(&url).acting_as(&admin).json(payment(key, &plan, "AM-8")),
        app.post(&url).acting_as(&admin).json(payment(key, &plan, "AM-8")),
    );
    first.assert_redirect();
    second.assert_redirect();

    only_subscription(&a.organization).await?;
    as_owner(async || {
        assert_eq!(SubscriptionPayment::query().count().await?, 1);
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_key_reused_for_different_data_is_rejected(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let b = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let key = str::uuid();

    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&admin)
        .json(payment(key, &plan, "AM-9"))
        .await
        .assert_redirect();

    let mut other_amount = payment(key, &plan, "AM-9");
    other_amount["amount_xaf"] = json!(90000);
    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&admin)
        .json(other_amount)
        .await
        .assert_unprocessable()
        .assert_invalid(&["idempotency_key"]);

    app.post(format!("/admin/organizations/{}/subscriptions", b.organization.id))
        .acting_as(&admin)
        .json(payment(key, &plan, "AM-10"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["idempotency_key"]);

    as_owner(async || {
        assert_eq!(SubscriptionPayment::query().count().await?, 1);
        Ok(())
    })
    .await?;
    as_owner(async || {
        assert_eq!(Subscription::query().count().await?, 1);
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_reference_already_recorded_is_rejected(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let url = format!("/admin/organizations/{}/subscriptions", a.organization.id);

    app.post(&url)
        .acting_as(&admin)
        .json(payment(str::uuid(), &plan, "AM-11"))
        .await
        .assert_redirect();

    app.post(&url)
        .acting_as(&admin)
        .json(payment(str::uuid(), &plan, " am-11"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["reference"]);

    as_owner(async || {
        assert_eq!(SubscriptionPayment::query().count().await?, 1);
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_validation_without_key_is_rejected(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let url = format!("/admin/organizations/{}/subscriptions", a.organization.id);

    let mut without_key = payment(str::uuid(), &plan, "AM-12");
    without_key.as_object_mut().unwrap().remove("idempotency_key");
    app.post(&url)
        .acting_as(&admin)
        .json(without_key)
        .await
        .assert_invalid(&["idempotency_key"]);

    let mut malformed_key = payment(str::uuid(), &plan, "AM-12");
    malformed_key["idempotency_key"] = json!("double-clic");
    app.post(&url)
        .acting_as(&admin)
        .json(malformed_key)
        .await
        .assert_invalid(&["idempotency_key"]);

    as_owner(async || {
        app.assert_database_empty("subscription_payments").await;
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_duplicate_keys_and_raw_references(_app: Application) -> laravel::Result<()> {
    as_owner(async || duplicate_keys_and_raw_references_are_refused().await).await
}

async fn duplicate_keys_and_raw_references_are_refused() -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let subscription = create!(Subscription::factory() {
        organization: &a.organization,
        plan: &plan,
    })
    .await?;
    let key = str::uuid();

    let insert = |key: Uuid, reference: &'static str| {
        let (organization_id, subscription_id, admin_id) = (a.organization.id, subscription.id, admin.id);
        async move {
            db::query!(
                "INSERT INTO subscription_payments
                    (organization_id, subscription_id, amount_xaf, payment_method, reference,
                     validated_by_admin_id, idempotency_key, paid_at)
                 VALUES ({organization_id}, {subscription_id}, 1000, 'cash', {reference},
                     {admin_id}, {key}, now())"
            )
            .statement()
            .await
        }
    };

    insert(key, "CASH-1").await?;
    assert!(
        insert(key, "CASH-2")
            .await
            .is_err_and(|error| db::is_unique_violation(&error))
    );
    assert!(
        insert(str::uuid(), "CASH-1")
            .await
            .is_err_and(|error| db::is_unique_violation(&error))
    );
    assert!(
        insert(str::uuid(), " CASH-3")
            .await
            .is_err_and(|error| db::is_check_violation(&error))
    );

    Ok(())
}

fn payment(key: Uuid, plan: &Plan, reference: &str) -> serde_json::Value {
    json!({
        "idempotency_key": key,
        "plan_id": plan.id,
        "billing_cycle": "monthly",
        "amount_xaf": 45000,
        "payment_method": "airtel_money",
        "reference": reference,
    })
}

async fn only_subscription(organization: &Organization) -> laravel::Result<Subscription> {
    let subscriptions = as_owner(async || {
        Subscription::query()
            .filter(Subscription::organization_id.eq(organization.id))
            .get()
            .await
    })
    .await?;
    assert_eq!(subscriptions.len(), 1);

    Ok(subscriptions.into_iter().next().unwrap())
}

#[laravel::test]
async fn the_validation_form_hands_out_a_fresh_key_on_each_opening(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    plan().await?;
    let url = format!("/admin/organizations/{}/subscriptions/create", a.organization.id);
    let keys = std::cell::RefCell::new(Vec::new());

    for _ in 0..2 {
        app.get(&url)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .component("Admin/Organizations/Subscriptions/Create")
            .equals("organization.id", a.organization.id)
            .has_count("plans", 1)
            .satisfies("idempotency_key", |key: Uuid| {
                keys.borrow_mut().push(key);
                true
            });
    }

    let keys = keys.into_inner();
    assert_ne!(keys[0], keys[1]);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_opens_the_validation_form(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let admin = super_admin().await?;

    for user in [&a.owner, &manager, &cashier] {
        app.get(format!(
            "/admin/organizations/{}/subscriptions/create",
            a.organization.id
        ))
        .acting_as(user)
        .await
        .assert_forbidden();
    }
    app.get("/admin/organizations/999999/subscriptions/create")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_validated_payment_returns_to_the_organizations_with_a_message(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;

    let mut cash = payment(str::uuid(), &plan, "");
    cash["payment_method"] = json!("cash");
    cash.as_object_mut().unwrap().remove("reference");

    let response = app
        .post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&admin)
        .json(cash)
        .await;
    response.assert_redirect_to("/admin/organizations");

    let subscription = only_subscription(&a.organization).await?;
    let ends_at = subscription.ends_at.in_tz("Africa/Libreville")?.format("%d/%m/%Y");
    response.assert_session_has(
        "status",
        format!(
            "Paiement validé pour {} : abonnement actif jusqu'au {ends_at}.",
            a.organization.name
        ),
    );
    as_owner(async || {
        let payment = SubscriptionPayment::query().first().await?.unwrap();
        assert_eq!(payment.reference, None);
        assert_eq!(payment.amount_xaf, 45000);
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn amounts_are_whole_positive_fcfa(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let url = format!("/admin/organizations/{}/subscriptions", a.organization.id);

    for amount in [json!(0), json!(-5000), json!(45000.5), json!("quarante")] {
        let mut body = payment(str::uuid(), &plan, "AM-20");
        body["amount_xaf"] = amount;
        app.post(&url)
            .acting_as(&admin)
            .json(body)
            .await
            .assert_invalid(&["amount_xaf"]);
    }

    for (field, value) in [
        ("plan_id", json!(999_999)),
        ("billing_cycle", json!("weekly")),
        ("payment_method", json!("card")),
    ] {
        let mut body = payment(str::uuid(), &plan, "AM-21");
        body[field] = value;
        app.post(&url)
            .acting_as(&admin)
            .json(body)
            .await
            .assert_invalid(&[field]);
    }

    as_owner(async || {
        app.assert_database_empty("subscription_payments").await;
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_retired_plan_cannot_be_sold(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let retired = as_owner(async || create!(Plan::factory() { is_active: false }).await).await?;

    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&admin)
        .json(payment(str::uuid(), &retired, "AM-30"))
        .await
        .assert_invalid_messages(&[("plan_id", "Ce forfait n'est plus proposé")]);

    as_owner(async || {
        app.assert_database_empty("subscriptions").await;
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn electronic_payments_need_a_transaction_reference(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = super_admin().await?;
    let plan = plan().await?;
    let url = format!("/admin/organizations/{}/subscriptions", a.organization.id);

    for method in ["airtel_money", "moov_money", "bank_transfer"] {
        for reference in [json!(null), json!(""), json!("   ")] {
            let mut body = payment(str::uuid(), &plan, "");
            body["payment_method"] = json!(method);
            body["reference"] = reference;
            app.post(&url)
                .acting_as(&admin)
                .json(body)
                .await
                .assert_invalid_messages(&[("reference", "Saisissez la référence de la transaction.")]);
        }
    }

    as_owner(async || {
        app.assert_database_empty("subscription_payments").await;
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn the_super_admin_creates_an_organization_with_its_owner(app: Application) -> laravel::Result<()> {
    let admin = super_admin().await?;

    app.get("/admin/organizations/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Organizations/Create");

    app.post("/admin/organizations")
        .acting_as(&admin)
        .json(json!({
            "name": "Groupe Libreville",
            "owner_name": "Claire Ndong",
            "phone": "+241 77 00 11 22",
            "email": "contact@libreville.ga",
            "owner_email": "CLAIRE@libreville.ga",
            "owner_password": "password123",
            "max_establishments": 3,
            "status": "trial",
        }))
        .await
        .assert_redirect_to("/admin/organizations");

    as_owner(async || {
        let org = Organization::query()
            .filter(Organization::name.eq("Groupe Libreville"))
            .first_or_fail()
            .await?;
        assert_eq!(org.status, OrganizationStatus::Trial);
        assert_eq!(org.max_establishments, 3);

        let owner = app::models::User::query()
            .filter(app::models::User::email.eq("claire@libreville.ga"))
            .first_or_fail()
            .await?;
        assert_eq!(owner.organization_id, Some(org.id));
        assert_eq!(owner.role, Role::Owner);

        let log = PlatformAuditLog::query()
            .filter(PlatformAuditLog::action.eq("organization.created"))
            .first_or_fail()
            .await?;
        assert_eq!(log.admin_id, admin.id);
        assert_eq!(log.organization_id, Some(org.id));
        assert!(log.payload.get("owner_password").is_none());

        Ok(())
    })
    .await?;

    app.post("/admin/organizations")
        .acting_as(&admin)
        .json(json!({
            "name": "Doublon",
            "owner_name": "Autre",
            "owner_email": "claire@libreville.ga",
            "owner_password": "password123",
            "max_establishments": 1,
            "status": "trial",
        }))
        .await
        .assert_invalid(&["owner_email"]);

    // Form submission with blank optional fields mirrors the Inertia `<Form>` payload.
    app.post("/admin/organizations")
        .acting_as(&admin)
        .form([
            ("name", "Bar Sans Contact"),
            ("owner_name", "Jean Mba"),
            ("phone", ""),
            ("email", ""),
            ("owner_email", "jean@sanscontact.ga"),
            ("owner_password", "password123"),
            ("max_establishments", "1"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_to("/admin/organizations");

    // Newly created owner can actually sign in.
    app.post("/login")
        .form([("email", "claire@libreville.ga"), ("password", "password123")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_super_admin_manages_plans_and_tenants_cannot(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;

    app.get("/admin/plans").acting_as(&a.owner).await.assert_forbidden();
    app.post("/admin/plans")
        .acting_as(&a.owner)
        .json(json!({
            "name": "Pirate",
            "slug": "pirate",
            "price_monthly_xaf": 1,
            "price_yearly_xaf": 1,
            "max_establishments": 99,
            "is_active": true,
        }))
        .await
        .assert_forbidden();

    app.post("/admin/plans")
        .acting_as(&admin)
        .json(json!({
            "name": "Solo",
            "slug": "solo",
            "price_monthly_xaf": 15000,
            "price_yearly_xaf": 150000,
            "max_establishments": 1,
            "is_active": true,
        }))
        .await
        .assert_redirect_to("/admin/plans");

    let created = as_owner(async || Plan::query().filter(Plan::slug.eq("solo")).first_or_fail().await).await?;

    app.get("/admin/plans")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Plans/Index")
        .has_count("plans", 1);

    // Toggle plan status via form payload `"0"` / `"1"`, matching `Admin/Plans/Index.tsx`.
    app.patch(format!("/admin/plans/{}", created.id))
        .acting_as(&admin)
        .form([
            ("name", "Solo Plus"),
            ("slug", "solo"),
            ("price_monthly_xaf", "20000"),
            ("price_yearly_xaf", "200000"),
            ("max_establishments", "2"),
            ("is_active", "0"),
        ])
        .await
        .assert_redirect_to("/admin/plans");

    as_owner(async || {
        let updated = Plan::find_or_fail(created.id).await?;
        assert_eq!(updated.name, "Solo Plus");
        assert_eq!(updated.price_monthly_xaf, 20000);
        assert_eq!(updated.max_establishments, 2);
        assert!(!updated.is_active);
        assert_eq!(
            PlatformAuditLog::query()
                .filter(PlatformAuditLog::action.eq("plan.created"))
                .count()
                .await?,
            1
        );
        assert_eq!(
            PlatformAuditLog::query()
                .filter(PlatformAuditLog::action.eq("plan.updated"))
                .count()
                .await?,
            1
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_super_admin_changes_organization_status_and_blocks_apply(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.patch(format!("/admin/organizations/{}/status", a.organization.id))
        .acting_as(&a.owner)
        .json(json!({ "status": "active" }))
        .await
        .assert_forbidden();

    app.patch(format!("/admin/organizations/{}/status", a.organization.id))
        .acting_as(&admin)
        .json(json!({ "status": "grace_period", "reason": "Relance envoyée" }))
        .await
        .assert_redirect_to("/admin/organizations");
    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Toujours modifiable", "is_active": true }))
        .await
        .assert_redirect();

    app.patch(format!("/admin/organizations/{}/status", a.organization.id))
        .acting_as(&admin)
        .json(json!({ "status": "read_only", "reason": "Fin de grâce" }))
        .await
        .assert_redirect_to("/admin/organizations");
    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Refusé", "is_active": true }))
        .await
        .assert_forbidden();

    app.patch(format!("/admin/organizations/{}/status", a.organization.id))
        .acting_as(&admin)
        .json(json!({ "status": "suspended", "reason": "Impayé" }))
        .await
        .assert_redirect_to("/admin/organizations");
    app.get("/terrain")
        .acting_as(&cashier)
        .await
        .assert_redirect_to("/subscription");

    app.get("/admin/audit-logs")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/AuditLogs/Index")
        .has_count("entries", 3);

    app.get("/admin/audit-logs")
        .acting_as(&a.owner)
        .await
        .assert_forbidden();

    app.put("/admin/audit-logs")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(405);
    app.patch("/admin/audit-logs")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(405);
    app.delete("/admin/audit-logs")
        .acting_as(&admin)
        .await
        .assert_status(405);

    Ok(())
}
