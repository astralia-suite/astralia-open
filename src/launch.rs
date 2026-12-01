//! Detached process spawning.

use std::os::unix::process::CommandExt;
use std::process::Command;

/// Spawns `argv` (searched in `PATH`) in a new session, without waiting for it.
pub fn spawn(argv: &[String]) -> bool {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]);
    // SAFETY: `setsid` is async-signal-safe.
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    cmd.spawn().is_ok()
}
