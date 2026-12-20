use crate::{
    process::{read_text, Runner, LIMIT},
    report::{Field, Status},
};
use std::{
    collections::HashSet,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

pub const SOURCES:[(&str,&str);15]=[
    ("Distribution","/etc/os-release · PRETTY_NAME"),
    ("Kernel","/proc/sys/kernel/osrelease"),
    ("Architecture","libc uname · machine"),
    ("Desktop","XDG_CURRENT_DESKTOP · recognized names only"),
    ("Display server","XDG_SESSION_TYPE · recognized session types only"),
    ("Processor","/proc/cpuinfo · model name or Hardware"),
    ("CPU cores","/proc/cpuinfo · unique physical ID + core ID and processor entries"),
    ("Memory","/proc/meminfo · MemTotal and MemAvailable, converted from KiB"),
    ("PCI tool version","/usr/bin/lspci --version · pciutils"),
    ("Graphics","/usr/bin/lspci -nnk · PCI classes 0300, 0302 and 0380"),
    ("Kernel driver","/usr/bin/lspci -nnk · Kernel driver in use for graphics controllers"),
    ("Audio devices","/proc/asound/cards · card headers only"),
    ("Steam launcher","Executable check at /usr/bin/steam"),
    ("Proton","Executable checks under ~/.local/share/Steam/steamapps/common/Proton {11.0,10.0,9.0,8.0,- Experimental}/proton"),
    ("Game disk space","libc statvfs · f_bavail × f_frsize on selected folder")
];

pub fn empty() -> Vec<Field> {
    SOURCES
        .iter()
        .map(|(n, m)| Field::new(n, Status::Skipped, "Not collected", m))
        .collect()
}

type Check = Result<String, (Status, String)>;
fn failed(reason: impl Into<String>) -> (Status, String) {
    (Status::Failed, reason.into())
}
fn skip(reason: &str) -> Check {
    Err((Status::Skipped, reason.into()))
}
fn get(path: &str) -> Check {
    read_text(Path::new(path), LIMIT).map_err(failed)
}
fn one(value: Option<&str>) -> Check {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty() && v.len() <= 512)
        .map(String::from)
        .ok_or_else(|| failed("Missing or malformed value"))
}
fn recognized(key: &str, choices: &[&str]) -> Check {
    let raw = std::env::var(key).unwrap_or_default();
    choices
        .iter()
        .find(|&&s| raw.split(':').any(|part| part.eq_ignore_ascii_case(s)))
        .map(|&s| s.to_string())
        .ok_or_else(|| (Status::Skipped, "Unknown session".into()))
}

fn architecture() -> Check {
    let mut info = std::mem::MaybeUninit::uninit();
    // SAFETY: uname initializes utsname on success. Only its machine member is read.
    let entry = unsafe {
        if libc::uname(info.as_mut_ptr()) != 0 {
            return Err(failed("uname failed"));
        }
        info.assume_init()
    };
    let data: Vec<u8> = entry
        .machine
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as u8)
        .collect();
    one(std::str::from_utf8(&data).ok())
}

fn cpu(s: &str) -> (Check, Check) {
    let mut cores = HashSet::new();
    let mut logical = 0;
    let mut model = None;
    for block in s.split("\n\n") {
        let attr = |key: &str| {
            block
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(k, _)| k.trim() == key)
                .map(|(_, v)| v.trim())
        };
        model = model
            .or_else(|| attr("model name"))
            .or_else(|| attr("Hardware"));
        if attr("processor")
            .and_then(|s| s.parse::<u32>().ok())
            .is_some()
        {
            logical += 1;
        }
        if let (Some(p), Some(c)) = (attr("physical id"), attr("core id")) {
            cores.insert((p, c));
        }
    }
    let count = match (cores.len(), logical) {
        (_, 0) => Err(failed("No processor entries")),
        (0, n) => Ok(format!("{n} logical · physical unknown")),
        (p, n) => Ok(format!("{p} physical · {n} logical")),
    };
    (one(model), count)
}
fn gib(bytes: u128) -> String {
    format!("{:.2} GiB", bytes as f64 / 1073741824.)
}
fn memory(s: &str) -> Check {
    let size = |key: &str| {
        s.lines()
            .find_map(|l| l.strip_prefix(key))?
            .trim()
            .strip_suffix(" kB")?
            .trim()
            .parse::<u64>()
            .ok()
    };
    match (size("MemTotal:"), size("MemAvailable:")) {
        (Some(t), Some(a)) if t > 0 && t >= a => Ok(format!(
            "{} total · {} available",
            gib(t as u128 * 1024),
            gib(a as u128 * 1024)
        )),
        _ => Err(failed("Missing or invalid memory counters")),
    }
}

fn pci(text: &str) -> (Check, Check) {
    let mut devices = Vec::new();
    let mut drivers = Vec::new();
    let mut graphics = false;
    let mut valid = false;
    for line in text.lines() {
        if !line.starts_with(char::is_whitespace) {
            graphics = false;
            valid |= line.contains("]: ");
            if let Some((class, desc)) = line.split_once("]: ") {
                graphics = ["[0300", "[0302", "[0380"]
                    .iter()
                    .any(|tag| class.ends_with(tag))
                    && !desc.is_empty();
                if graphics {
                    devices.push(desc);
                    drivers.push("unknown");
                }
            }
        } else if graphics {
            if let Some(d) = line.trim().strip_prefix("Kernel driver in use: ") {
                if !d.is_empty() {
                    *drivers.last_mut().unwrap() = d;
                }
            }
        }
    }
    if !valid {
        let e = Err(failed("Unrecognized PCI output"));
        return (e.clone(), e);
    }
    if devices.is_empty() {
        return (
            skip("No supported PCI display class"),
            skip("No graphics device found"),
        );
    }
    let driver = if drivers.iter().all(|s| *s == "unknown") {
        skip("No driver reported")
    } else {
        Ok(drivers.join(", "))
    };
    (Ok(devices.join("\n")), driver)
}
fn executable(p: &Path) -> Result<bool, (Status, String)> {
    match p.metadata() {
        Ok(m) => Ok(m.is_file() && m.permissions().mode() & 0o111 != 0),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(failed("Could not inspect executable")),
    }
}
fn proton() -> Check {
    let base = PathBuf::from(std::env::var_os("HOME").ok_or_else(|| failed("No home directory"))?)
        .join(".local/share/Steam/steamapps/common");
    let mut found = Vec::new();
    for version in ["11.0", "10.0", "9.0", "8.0", "- Experimental"] {
        let name = format!("Proton {version}");
        if executable(&base.join(&name).join("proton"))? {
            found.push(name);
        }
    }
    if found.is_empty() {
        skip("No matching executable in default library")
    } else {
        Ok(found.join(", "))
    }
}

pub fn disk(path: Option<&Path>) -> Field {
    let result = (|| {
        let Some(p) = path else {
            return skip("No game folder selected");
        };
        let name = std::ffi::CString::new(p.as_os_str().as_encoded_bytes())
            .map_err(|_| failed("Invalid folder"))?;
        let mut info = std::mem::MaybeUninit::uninit();
        // SAFETY: A valid NUL-terminated path and writable buffer. Only read on success.
        unsafe {
            if libc::statvfs(name.as_ptr(), info.as_mut_ptr()) != 0 {
                return Err(failed("Folder unavailable or access denied"));
            }
            let st = info.assume_init();
            Ok(format!(
                "{} available",
                gib(st.f_bavail as u128 * st.f_frsize as u128)
            ))
        }
    })();
    field(14, result)
}
fn field(index: usize, result: Check) -> Field {
    let (name, method) = SOURCES[index];
    let (status, value) = match result {
        Ok(v) => (Status::Succeeded, v),
        Err(e) => e,
    };
    Field::new(name, status, value, method)
}

pub fn collect(r: &impl Runner, folder: Option<&Path>, mut emit: impl FnMut(Field)) {
    emit(field(
        0,
        get("/etc/os-release").and_then(|s| {
            one(s
                .lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME="))
                .map(|v| v.trim_matches(['"', '\''])))
        }),
    ));
    emit(field(
        1,
        get("/proc/sys/kernel/osrelease").and_then(|s| one(s.lines().next())),
    ));
    emit(field(2, architecture()));
    emit(field(
        3,
        recognized(
            "XDG_CURRENT_DESKTOP",
            &[
                "GNOME", "KDE", "Hyprland", "Niri", "sway", "XFCE", "Cinnamon", "LXQt", "MATE",
                "COSMIC", "i3",
            ],
        ),
    ));
    emit(field(
        4,
        recognized("XDG_SESSION_TYPE", &["Wayland", "X11"]),
    ));
    let (model, cores) = get("/proc/cpuinfo")
        .map(|s| cpu(&s))
        .unwrap_or_else(|e| (Err(e.clone()), Err(e)));
    emit(field(5, model));
    emit(field(6, cores));
    emit(field(7, get("/proc/meminfo").and_then(|s| memory(&s))));
    let tool = "/usr/bin/lspci";
    emit(field(
        8,
        r.run(tool, &["--version"]).map_err(failed).and_then(|s| {
            one(s
                .trim()
                .strip_prefix("lspci version ")
                .filter(|v| v.split('.').all(|part| part.parse::<u32>().is_ok())))
        }),
    ));
    let (devices, drivers) = r
        .run(tool, &["-nnk"])
        .map(|s| pci(&s))
        .unwrap_or_else(|e| (Err(failed(&e)), Err(failed(e))));
    emit(field(9, devices));
    emit(field(10, drivers));
    emit(field(
        11,
        get("/proc/asound/cards").and_then(|s| {
            let headers = s
                .lines()
                .filter_map(|l| l.split_once("]: "))
                .filter(|(prefix, _)| prefix.contains('['))
                .map(|(_, v)| v.trim())
                .collect::<Vec<_>>();
            if headers.is_empty() {
                skip("No ALSA card headers")
            } else {
                Ok(headers.join("\n"))
            }
        }),
    ));
    emit(field(
        12,
        executable(Path::new("/usr/bin/steam")).and_then(|ok| {
            if ok {
                Ok("Executable present · version unknown".into())
            } else {
                skip("Not found at checked location")
            }
        }),
    ));
    emit(field(13, proton()));
    emit(disk(folder));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_and_malformed() {
        assert!(memory("MemTotal: nonsense").is_err());
        assert!(cpu("broken").1.is_err());
        assert_eq!(pci("error").0.unwrap_err().0, Status::Failed);
        assert_eq!(
            pci("00:01 Audio [0403]: Audio").0.unwrap_err().0,
            Status::Skipped
        );
        assert_eq!(disk(None).status, Status::Skipped);
        assert_eq!(
            disk(Some(Path::new("/does/not/exist"))).status,
            Status::Failed
        );
    }
    #[test]
    fn pci_multi() {
        let (d,r)=pci("00:0 VGA [0300]: Iris\n\tKernel driver in use: i915\n01:0 3D [0302]: Chip\n\tKernel driver in use: nouveau\n02 Audio [0403]: Card");
        assert_eq!(d.unwrap(), "Iris\nChip");
        assert_eq!(r.unwrap(), "i915, nouveau");
    }
}
