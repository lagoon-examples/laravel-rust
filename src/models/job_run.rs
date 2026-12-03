use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct JobRun {
    pub id: u64,
    pub dispatched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
