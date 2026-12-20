use std::{
    fs::File,
    io::{ErrorKind, Read},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub const LIMIT: usize = 128 * 1024;
const TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Debug)]
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub exit: Option<i32>,
}

pub trait Runner {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, String>;
}

pub struct Local;
impl Runner for Local {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        // No shell, path search, device lookup over DNS, or inherited environment.
        let mut cmd = Command::new(program);
        cmd.args(args).env_clear().env("LC_ALL", "C");
        let out = execute(cmd, TIMEOUT, &AtomicBool::new(false))?;
        match out.exit {
            Some(0) if !out.stdout.trim().is_empty() => Ok(out.stdout),
            Some(0) => Err("No output returned".into()),
            Some(n) => Err(format!("Tool exited with status {n}")),
            None => Err("Tool interrupted".into()),
        }
    }
}

fn nonblocking(file: &impl AsRawFd) -> Result<(), String> {
    // SAFETY: The pipe is owned for this call and its descriptor remains open.
    unsafe {
        let fd = file.as_raw_fd();
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags < 0 || libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
            return Err("Could not configure output pipe".into());
        }
    }
    Ok(())
}

fn drain(pipe: &mut impl Read, dest: &mut Vec<u8>, other: usize) -> Result<(), String> {
    let mut buf = [0u8; 8192];
    loop {
        match pipe.read(&mut buf) {
            Ok(0) => return Ok(()),
            Ok(n) if dest.len() + other + n <= LIMIT => dest.extend_from_slice(&buf[..n]),
            Ok(_) => return Err("Output exceeded 128 KiB. Use a smaller log excerpt.".into()),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
            Err(_) => return Err("Could not read output".into()),
        }
    }
}

/// Launch a directly selected absolute path without passing the reporter's
/// unrelated environment (API keys, session cookies or shell configuration).
pub fn launch_command(path: &Path) -> Command {
    let mut cmd = Command::new(path);
    cmd.env_clear().env("PATH", "/usr/bin:/bin");
    for key in [
        "HOME",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "XAUTHORITY",
        "LANG",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    if let Some(dir) = path.parent() {
        cmd.current_dir(dir);
    }
    cmd
}

pub fn execute(
    mut command: Command,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<Output, String> {
    let start = Instant::now();
    if cancel.load(Ordering::Relaxed) {
        return Err("Stopped".into());
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            match e.kind() {
                ErrorKind::NotFound => "Program or interpreter not found",
                ErrorKind::PermissionDenied => "Permission denied. Check executable permissions.",
                _ => "Could not start program. Check the executable format.",
            }
            .to_string()
        })?;
    let result = (|| {
        let (mut stdout, mut stderr) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
        nonblocking(&stdout)?;
        nonblocking(&stderr)?;
        let (mut a, mut b) = (Vec::new(), Vec::new());
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Stopped. Output discarded.".into());
            }
            if start.elapsed() >= timeout {
                return Err("Process timed out. Output discarded.".into());
            }
            let status = child.try_wait().map_err(|_| "Could not get exit status")?;
            drain(&mut stdout, &mut a, b.len())?;
            drain(&mut stderr, &mut b, a.len())?;
            if let Some(status) = status {
                return Ok(Output {
                    stdout: String::from_utf8_lossy(&a).into_owned(),
                    stderr: String::from_utf8_lossy(&b).into_owned(),
                    exit: status.code(),
                });
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

pub fn read_text(path: &Path, limit: usize) -> Result<String, String> {
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)
        .map_err(|e| {
            match e.kind() {
                ErrorKind::NotFound => "Source not found",
                ErrorKind::PermissionDenied => "Read permission denied",
                _ => "Could not open source",
            }
            .to_string()
        })?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("Select a regular text file".into());
    }
    let mut s = String::new();
    file.take((limit + 1) as u64)
        .read_to_string(&mut s)
        .map_err(|_| "Expected readable UTF-8 text")?;
    if s.len() > limit {
        return Err(format!("Too large. Select up to {} KiB.", limit / 1024));
    }
    if s.contains('\0') {
        return Err("Binary content is unsupported".into());
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeout_and_limit() {
        let mut cmd = Command::new("/usr/bin/sleep");
        cmd.arg("2");
        let t = Instant::now();
        assert!(
            execute(cmd, Duration::from_millis(50), &AtomicBool::new(false))
                .unwrap_err()
                .contains("timed out")
        );
        assert!(t.elapsed() < Duration::from_secs(1));
        assert!(Local
            .run("/usr/bin/yes", &[])
            .unwrap_err()
            .contains("128 KiB"));
    }

    #[test]
    fn missing_nonzero_and_literal_args() {
        assert!(Local
            .run("/no/such/program", &[])
            .unwrap_err()
            .contains("not found"));
        assert!(Local
            .run("/usr/bin/false", &[])
            .unwrap_err()
            .contains("status"));
        assert_eq!(
            Local
                .run("/usr/bin/printf", &["%s", "$(exit 3); *"])
                .unwrap(),
            "$(exit 3); *"
        );
    }

    #[test]
    fn stop_and_two_pipes() {
        let stop = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(40));
                stop.store(true, Ordering::Relaxed);
            });
            let mut cmd = Command::new("/usr/bin/sleep");
            cmd.arg("2");
            assert!(execute(cmd, TIMEOUT, &stop)
                .unwrap_err()
                .contains("Stopped"));
        });
        let mut cmd = Command::new("/usr/bin/ls");
        cmd.args(["/proc/version", "/never/existed"]);
        let o = execute(cmd, TIMEOUT, &AtomicBool::new(false)).unwrap();
        assert!(!o.stderr.is_empty() && !o.stdout.is_empty());
    }
}
