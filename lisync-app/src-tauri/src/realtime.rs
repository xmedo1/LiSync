//! WebKitGTK gives a few of its threads real-time priority. Older versions, when they set it
//! without rtkit, leave the soft RLIMIT_RTTIME equal to the hard one, so a thread that runs
//! too long without sleeping gets SIGKILL and LiSync closes without a word. With a lower soft
//! limit the kernel sends SIGXCPU first, and WebKitGTK moves the threads back to normal priority.

use rlimit::{INFINITY, Resource};

pub fn leave_time_to_slow_down() {
    match lower_soft_limit() {
        Ok(Some((before, after))) => {
            log::info!("Lowered the real-time limit from {before} µs to {after} µs");
        }
        Ok(None) => {}
        Err(error) => log::warn!("Could not lower the real-time limit: {error}"),
    }
}

// Gives the soft limit before and after the change, in microseconds
fn lower_soft_limit() -> std::io::Result<Option<(u64, u64)>> {
    let (soft, hard) = Resource::RTTIME.get()?;
    if soft != hard || hard == INFINITY {
        return Ok(None);
    }
    let lower = hard / 4 * 3;
    Resource::RTTIME.set(lower, hard)?;
    Ok(Some((soft, lower)))
}
