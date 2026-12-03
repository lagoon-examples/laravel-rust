use laravel::config::Section;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::storage;

use crate::config::lagoon::Lagoon;
use crate::console::HEARTBEAT_FILE;
use crate::models::JobRun;

pub async fn show(lagoon: Section<Lagoon>) -> laravel::Result<Page> {
    let postgres_version = db::query!("SHOW server_version").scalar::<String>().await?;
    let job_runs = JobRun::query().latest(JobRun::created_at).limit(5).get().await?;
    let scheduler_heartbeat = if storage::exists(HEARTBEAT_FILE).await? {
        Some(String::from_utf8_lossy(&storage::get(HEARTBEAT_FILE).await?).into_owned())
    } else {
        None
    };

    Ok(inertia::render(
        "Status",
        props! {
            laravelVersion => laravel::VERSION,
            lagoonProject => lagoon.project.clone(),
            lagoonEnvironment => lagoon.environment.clone(),
            postgresVersion => postgres_version,
            jobRuns => job_runs,
            schedulerHeartbeat => scheduler_heartbeat,
            now => laravel::now().timestamp(),
        },
    ))
}
