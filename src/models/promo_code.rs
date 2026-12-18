use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PromoCode {
    pub id: i64,
    pub code: String,
    pub discount_percent: Option<i32>,
    pub free_months: Option<i32>,
    pub max_uses: Option<i32>,
    #[default]
    pub current_uses: i32,
    pub expires_at: Option<Timestamp>,
    #[default]
    pub is_active: bool,
}
