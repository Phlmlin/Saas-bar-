use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Plan {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub price_monthly_xaf: i64,
    pub price_yearly_xaf: i64,
    pub max_establishments: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Plan)]
pub struct PlanFactory;

impl PlanFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Plan> {
        create!(Plan {
            name: fake.word(),
            slug: fake.unique().slug(),
            price_monthly_xaf: 25_000_i64,
            price_yearly_xaf: 250_000_i64,
            max_establishments: 1,
        })
    }
}
