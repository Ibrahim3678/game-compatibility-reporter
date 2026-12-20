use game_compatibility_reporter::{
    collect,
    privacy::{Privacy, DEFAULT},
    process::{self, Local, Runner},
    report::{save_new, Field, Format, Report, Status},
};
use std::{fs, os::unix::fs::PermissionsExt};
use tempfile::tempdir;

struct Fake(bool);
impl Runner for Fake {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        assert_eq!(program, "/usr/bin/lspci");
        if !self.0 {
            return Err("Program not found".into());
        }
        match args{
            ["--version"]=>Ok("lspci version 3.15.0\n".into()),
            ["-nnk"]=>Ok("00:02.0 VGA compatible controller [0300]: Sample GPU [1234:5678]\n\tSubsystem: Ignored\n\tKernel driver in use: simple\n".into()),
            _=>panic!("unexpected arguments")
        }
    }
}

#[test]
fn mocked_collector_handles_success_and_missing_program() {
    let dir = tempdir().unwrap();
    for present in [true, false] {
        let mut fields = vec![];
        collect::collect(&Fake(present), Some(dir.path()), |f| fields.push(f));
        assert_eq!(fields.len(), collect::SOURCES.len());
        for (f, (n, m)) in fields.iter().zip(collect::SOURCES) {
            assert_eq!((f.name, f.method), (n, m));
        }
        if present {
            assert_eq!(fields[8].value, "3.15.0");
            assert_eq!(fields[9].value, "Sample GPU [1234:5678]");
            assert_eq!(fields[10].value, "simple");
        } else {
            assert!(fields[8..11].iter().all(|f| f.status == Status::Failed));
        }
        assert_eq!(fields[14].status, Status::Succeeded);
        assert!(!fields[14].value.contains('/'));
    }
}

#[test]
fn both_exports_are_private_new_files_and_match_preview() {
    let dir = tempdir().unwrap();
    let mut r = Report::default();
    r.game[4] = Field::manual(
        "Issue description",
        "Crash <img>\n# title\n\"quoted\"",
        "Manual entry",
    );
    r.launch_output = Field::manual(
        "Launch output",
        "/home/someone/games\nserial: A1234\n10.0.0.1\nBearer TESTVALUE\nworks",
        "Test",
    );
    for (ext, fmt) in [("md", Format::Markdown), ("json", Format::Json)] {
        let path = dir.path().join(format!("export.{ext}"));
        let text = r.render(fmt, &Privacy::default(), DEFAULT);
        save_new(&path, &text).unwrap();
        assert!(save_new(&path, "overwrite").is_err());
        let saved = fs::read_to_string(&path).unwrap();
        assert_eq!(saved, text);
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        for v in ["someone", "A1234", "10.0.0.1", "TESTVALUE"] {
            assert!(!text.contains(v));
        }
        assert!(text.contains("works"));
        match fmt {
            Format::Json => {
                let v: serde_json::Value = serde_json::from_str(&saved).unwrap();
                assert_eq!(v["game"][4]["value"], r.game[4].value);
                assert_eq!(v["launch_output"]["status"], "succeeded");
                assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
                assert_eq!(v["collected_at_utc"], r.collected_at_utc);
            }
            Format::Markdown => assert!(saved.contains("\n    # title\n")),
        }
    }
}

#[test]
fn rejects_oversized_invalid_and_non_regular_logs() {
    let dir = tempdir().unwrap();
    assert!(process::read_text(dir.path(), 128).is_err());
    let path = dir.path().join("log");
    for bytes in [&b"abc\0def"[..], &[255], &[42; 129]] {
        fs::write(&path, bytes).unwrap();
        assert!(process::read_text(&path, 128).is_err());
    }
    fs::write(&path, "GPU reset").unwrap();
    assert_eq!(process::read_text(&path, 128).unwrap(), "GPU reset");
}

// A fresh test process avoids modifying the parent test harness environment.
// The kernel terminates the test thread or a new child on socket creation or connect.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn deny_network() {
    let mut filter = [
        libc::sock_filter {
            code: 0x20,
            jt: 0,
            jf: 0,
            k: 0,
        }, // load syscall number
        libc::sock_filter {
            code: 0x15,
            jt: 2,
            jf: 0,
            k: libc::SYS_socket as u32,
        },
        libc::sock_filter {
            code: 0x15,
            jt: 1,
            jf: 0,
            k: libc::SYS_connect as u32,
        },
        libc::sock_filter {
            code: 0x06,
            jt: 0,
            jf: 0,
            k: libc::SECCOMP_RET_ALLOW,
        },
        libc::sock_filter {
            code: 0x06,
            jt: 0,
            jf: 0,
            k: libc::SECCOMP_RET_KILL_PROCESS,
        },
    ];
    let program = libc::sock_fprog {
        len: filter.len() as u16,
        filter: filter.as_mut_ptr(),
    };
    // SAFETY: Both filter and descriptor are alive while the kernel copies the program.
    unsafe {
        assert_eq!(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0), 0);
        assert_eq!(
            libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &program),
            0
        );
    }
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn offline_workflow_and_environment_isolation() {
    const SENTINEL: &str = "nothingShouldIncludeThis";
    if std::env::var("GCR_TEST_CHILD").as_deref() != Ok("yes") {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "offline_workflow_and_environment_isolation"])
            .env("GCR_TEST_CHILD", "yes")
            .env("AWS_SECRET_ACCESS_KEY", SENTINEL)
            .env("XDG_CURRENT_DESKTOP", SENTINEL)
            .env("XDG_SESSION_TYPE", SENTINEL)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let dir = tempdir().unwrap();
    deny_network();
    let launch = process::launch_command(std::path::Path::new("/usr/bin/true"));
    assert!(launch
        .get_envs()
        .all(|(key, _)| key != "AWS_SECRET_ACCESS_KEY"));
    assert_eq!(Local.run("/usr/bin/env", &[]).unwrap(), "LC_ALL=C\n");
    let mut r = Report::default();
    r.system.clear();
    collect::collect(&Local, Some(dir.path()), |f| r.system.push(f));
    assert!(!r
        .system
        .iter()
        .any(|f| f.value.contains(SENTINEL) || f.value.contains("AWS_SECRET_ACCESS_KEY")));
    assert!(r.system[3..5].iter().all(|f| f.status == Status::Skipped));
    if std::path::Path::new("/usr/bin/lspci").is_file() {
        assert_eq!(r.system[8].status, Status::Succeeded);
        assert_ne!(r.system[9].status, Status::Failed);
    }
    r.game[4]=Field::manual("Issue description",&format!("token: {SENTINEL}\nCookie: {SENTINEL}\nPassword: {SENTINEL}\nAWS_SECRET_ACCESS_KEY={SENTINEL}\n/usr/bin/game --test {SENTINEL}"),"Manual entry");
    for (i, format) in [Format::Markdown, Format::Json].into_iter().enumerate() {
        let text = r.render(format, &Privacy::local(), [false; 5]);
        assert!(!text.contains(SENTINEL));
        save_new(&dir.path().join(i.to_string()), &text).unwrap();
    }
}
