//! WebKitGTK gives a few of its threads real-time priority, and LiSync's audio asks for it too.
//! After start, something sets the hard and soft RLIMIT_RTTIME to the same 200 ms, so a thread
//! that runs too long without sleeping gets SIGKILL and LiSync closes without a word. A limit set
//! here first stays, and its lower soft part makes the kernel send SIGXCPU before the hard one is
//! reached; WebKitGTK then moves its threads back to normal priority.

use rlimit::{INFINITY, Resource};

// The most rtkit allows by default, which is what gets set otherwise
const DEFAULT_HARD_LIMIT: u64 = 200_000;

pub fn leave_time_to_slow_down() {
    match lower_soft_limit() {
        Ok(Some((soft, hard))) => {
            log::info!("Set the real-time limit to {soft} µs, at most {hard} µs");
        }
        Ok(None) => {}
        Err(error) => log::warn!("Could not set the real-time limit: {error}"),
    }
}

// Gives the new soft and hard limit, in microseconds, when they changed
fn lower_soft_limit() -> std::io::Result<Option<(u64, u64)>> {
    let (soft, hard) = Resource::RTTIME.get()?;
    let hard = if hard == INFINITY {
        DEFAULT_HARD_LIMIT
    } else {
        hard
    };
    let lower = hard / 4 * 3;
    if soft <= lower {
        return Ok(None);
    }
    Resource::RTTIME.set(lower, hard)?;
    Ok(Some((lower, hard)))
}
