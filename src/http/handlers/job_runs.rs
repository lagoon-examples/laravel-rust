use laravel::prelude::*;

use crate::jobs::RecordJobRun;

pub async fn store() -> laravel::Result<Redirect> {
    RecordJobRun {
        dispatched_at: laravel::now().timestamp(),
    }
    .dispatch()
    .await?;

    Ok(Redirect::back())
}
