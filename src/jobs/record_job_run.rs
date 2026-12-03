use laravel::model::create;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;

use crate::models::JobRun;

#[derive(Queueable)]
pub struct RecordJobRun {
    pub dispatched_at: Timestamp,
}

#[job]
impl RecordJobRun {
    pub async fn handle(self) -> laravel::Result<()> {
        create!(JobRun {
            dispatched_at: self.dispatched_at
        })
        .await?;

        Ok(())
    }
}
