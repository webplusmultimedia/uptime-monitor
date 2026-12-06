use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct Check {
    pub id: u64,
    pub monitor_id: u64,
    pub is_up: bool,
    pub status_code: Option<i64>,
    pub response_time_ms: Option<i64>,
    pub error: Option<String>,
    pub checked_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(Check)]
pub struct CheckFactory;

impl CheckFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Check> {
        create!(Check {
            monitor: Monitor::factory(),
            is_up: true,
            status_code: 200,
            response_time_ms: 120,
            checked_at: laravel::now(),
        })
    }

    pub fn down(self) -> Self {
        self.state(|check, _| check.is_up(false).status_code(500))
    }

    pub fn at(self, checked_at: Timestamp) -> Self {
        self.state(move |check, _| check.checked_at(checked_at))
    }
}
