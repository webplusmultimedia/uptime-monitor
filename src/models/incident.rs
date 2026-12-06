use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct Incident {
    pub id: u64,
    pub monitor_id: u64,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub cause: String,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

impl Incident {
    pub fn duration_seconds(&self) -> Option<i64> {
        self.resolved_at
            .map(|resolved_at| resolved_at.as_second() - self.started_at.as_second())
    }
}

#[factory(Incident)]
pub struct IncidentFactory;

impl IncidentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Incident> {
        create!(Incident {
            monitor: Monitor::factory(),
            started_at: laravel::now(),
            cause: "Code 500 reçu",
        })
    }

    pub fn resolved(self) -> Self {
        self.state(|incident, _| incident.resolved_at(laravel::now()))
    }
}
