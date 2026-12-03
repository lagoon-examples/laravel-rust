use app::jobs::RecordJobRun;
use app::models::JobRun;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_status_page_renders(app: Application) {
    app.get("/status")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Status")
        .has("postgresVersion")
        .has("jobRuns");
}

#[laravel::test]
async fn dispatching_a_job_queues_it(app: Application) {
    let queue = queue::fake();

    app.post("/job-runs").await.assert_redirect();

    queue.assert_pushed::<RecordJobRun>();
}

#[laravel::test]
async fn the_job_records_its_run(_app: Application) -> laravel::Result<()> {
    let dispatched_at: Timestamp = "2026-12-01T12:00:00Z".parse()?;

    RecordJobRun { dispatched_at }.handle().await?;

    let runs = JobRun::query().get().await?;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].dispatched_at, dispatched_at);

    Ok(())
}
