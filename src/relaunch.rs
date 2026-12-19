//! Starting Yapfast again in a new process: after an update, for the GPU
//! setting, or on the CPU when the GPU failed.

use anyhow::{Context, Result};

use crate::{GPU_FALLBACK_REASON, OPEN_LINK};

/// The window system allows one renderer per process, so a failed GPU start,
/// or a changed renderer setting, continues in a new process after this one
/// released its session and runtime. `arguments` are
/// [`Start::restart_arguments`](crate::Start::restart_arguments).
pub fn relaunch(arguments: &[String], gpu_failure: Option<&str>, link: Option<&str>) -> Result<()> {
    let program = std::env::current_exe().context("could not find Yapfast to restart it")?;
    relaunch_program(&program, arguments, gpu_failure, link)
}

/// [`relaunch`] with another file, such as the AppImage an update replaced the
/// running one with, whose old path inside its mount is gone.
pub fn relaunch_program(
    program: &std::path::Path,
    arguments: &[String],
    gpu_failure: Option<&str>,
    link: Option<&str>,
) -> Result<()> {
    let mut command = std::process::Command::new(program);
    command.args(arguments);
    #[cfg(feature = "plugins")]
    if yapfast_core::plugins::safe_mode() {
        command.arg(crate::NO_PLUGINS);
    }
    match gpu_failure {
        Some(reason) => command
            .args(["--renderer", "software"])
            .env(GPU_FALLBACK_REASON, reason),
        None => command.env_remove(GPU_FALLBACK_REASON),
    };
    // Last, as nothing after it is read.
    if let Some(link) = link {
        command.args([OPEN_LINK, link]);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(command.exec()).context("could not restart Yapfast")
    }
    #[cfg(not(unix))]
    {
        // Waiting for the replacement would keep this process and its stopped
        // window alive until the new client closes.
        command.spawn().context("could not restart Yapfast")?;
        std::process::exit(0);
    }
}
