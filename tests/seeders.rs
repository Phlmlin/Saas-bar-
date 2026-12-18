use app::seeders::allows_demo_accounts;
use laravel::config::app::Environment;

#[test]
fn demo_accounts_exist_only_on_development_and_test_databases() {
    assert!(allows_demo_accounts(&Environment::Local));
    assert!(allows_demo_accounts(&Environment::Testing));

    assert!(!allows_demo_accounts(&Environment::Production));
    assert!(!allows_demo_accounts(&Environment::Staging));
    assert!(!allows_demo_accounts(&Environment::Other("preview".into())));
}
