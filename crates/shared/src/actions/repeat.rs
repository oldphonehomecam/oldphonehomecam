//! Jobs that run again and again, off the async threads.

use std::time::Duration;

/// Run `job` now and then every `recording`, off the async threads.
pub fn every(recording: Duration, job: impl Fn() + Send + Sync + 'static) {
    let job = std::sync::Arc::new(job);
    tokio::spawn(async move {
        loop {
            let j = job.clone();
            let _ = tokio::task::spawn_blocking(move || j()).await;
            tokio::time::sleep(recording).await;
        }
    });
}
