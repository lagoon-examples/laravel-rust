mod inspire;

use laravel::schedule::{self, Schedule};
use laravel::storage;

pub const HEARTBEAT_FILE: &str = "status/scheduler-heartbeat";

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(write_heartbeat).every_minute();
}

async fn write_heartbeat() -> laravel::Result<()> {
    storage::put(HEARTBEAT_FILE, laravel::now().timestamp().to_string()).await?;

    Ok(())
}
