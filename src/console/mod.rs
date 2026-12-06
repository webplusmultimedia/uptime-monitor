use laravel::schedule::{self, Schedule};

use crate::actions::monitors;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(dispatch_due_checks).every_minute();
    schedule.call(prune_old_checks).daily();
}

async fn dispatch_due_checks() -> laravel::Result<()> {
    monitors::dispatch_due_checks().await?;

    Ok(())
}

async fn prune_old_checks() -> laravel::Result<()> {
    monitors::prune_old_checks().await?;

    Ok(())
}
