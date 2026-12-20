//! Irreversible line filtering is separate from the user's optional masks.
use regex::{Regex, RegexBuilder};
use std::{net::Ipv6Addr, sync::LazyLock};

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}
static BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?ix)
 (?:pass(?:word|phrase|wd)|\bpass\s*[:=]|pwd|secret|token|cookie|bearer|authorization|credential|private[\s_-]*key|api[\s_-]*key|access[\s_-]*key|auth(?:entication)?|session[\s_-]*id|client[\s_-]*id|ssh[-_]rsa|ssh-ed25519|set-cookie|signature|oauth|x-api|basic\s+[a-z0-9+/]{6}|keyring|jwt|login\s*[:=]|\.netrc|environ(?:ment)?\b|printenv|(?:^|\s)env\b)
 | (?:[a-z][a-z0-9+.-]*://|www\.|[a-z0-9._%+-]+@[a-z0-9.-]+)
 | (?:gh[pousr]_|github_pat_|glpat-|sk-|AKIA|ASIA|xox[baprs]-|AIza)[a-z0-9_-]{5,}
 | [a-z0-9+/_=-]{32,}
 | (?:cmd(?:line)?|command(?:\s*line)?|argv|launch\s*(?:options|command|args|parameters)|exec(?:uting|ve)?|spawn(?:ing)?|starting\s+process)\s*[:=]|\b(?:cmdline|command\s*line|argv|executing|launch\s+options|spawn(?:ing)?|exec)\s+
 | \brunning\s*[:=] | ^\s*(?:exec|run|launch|spawn|start|running)\s+["']?(?:/|\./|\S+\.exe)
 | (?:^|\s)[-$]\S*-\w | (?:^|\s)-[a-z]+\b | (?:^|\s)[>$]\s+ | \b(?:bash|sh|zsh|fish|wine(?:64)?|flatpak|python3?)\s+[/~.a-z"']
 | ^\s*(?:\./|\.\./|~/|/opt/|/home/|/tmp/)\S+\s+\S
 | (?:^|\s|")/(?:usr/)?(?:local/)?(?:s?bin|libexec)/\S+
 | ^\s*["']?(?:\./|/)\S+["']?\s+["']?\S+
 | (?:\.exe|\.sh|\.appimage)\s+\S
 | [a-z_][a-z0-9_.-]*["']?\s*=
 | (?-i:\b(?:HOME|PATH|USER|SHELL|LANG|DISPLAY|EDITOR|PWD|MAIL|TERM))\s*:\s*\S
 | \$\{?[a-z_]
"#)
});
static ENV: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?m)(?:^|[\s"'])\b[A-Z][A-Z0-9]*_[A-Z0-9_]+["']?\s*:\s*\S|(?:^|\s)(?:AWS|XDG|LD|PROTON|STEAM|GITHUB|SSH|DYLD|VK_ICD)_[A-Z_0-9]+\b"#,
    )
});
static LABEL: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?i)(?:pass(?:word|phrase)|token|secret|cookie|credential|private[_-]?key|api[_-]?key|authorization|command(?: line)?|argv)["']?\s*[:=]\s*$"#,
    )
});
static ANSI: LazyLock<Regex> = LazyLock::new(|| re(r"\x1b\[[0-9;?]*[ -/]*[@-~]"));
static HOME: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?i)(?:/(?:var/)?home/[^/\\\s"']+|/run/user/\d+|/root\b|[a-z]:[\\/]users[\\/][^\\/\s"']+|/users/[^/\s"']+)"#,
    )
});
static USER: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?i)\b(?:user(?:name)?|owner|account|player)\s*[:=]\s*["']?[^\s,;"']+"#)
});
static HOST: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?i)\b(?:host(?:name)?|machine|server|node)\s*[:=]\s*["']?[^\s,;"']+|\b(?:[a-z0-9-]+\.)+(?:local|lan|com|net|org|io|dev)\b"#,
    )
});
static SERIAL: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?i)\b(?:serial(?:[ _-]?(?:number|no|id))?|s/n|uuid|machine[-_ ]?id|device[-_ ]?id|steamid(?:64)?)\b["']?\s*[:#=-]?\s*["']?[a-z0-9_.:/-]+|\b[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\b|\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b|\b\d{15,20}\b"#,
    )
});
static IP: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)[0-9a-f:.]*:[0-9a-f:.]*:[0-9a-f:.]*|\b(?:\d{1,3}\.){3}\d{1,3}\b"));
static IPV4: LazyLock<Regex> = LazyLock::new(|| re(r"\b(?:\d{1,3}\.){3}\d{1,3}\b"));
static START_KEY: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)-+BEGIN [^-]*KEY.*-+"));
static END_KEY: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)-+END [^-]*KEY.*-+"));

pub const MASKS: [&str; 5] = [
    "Home paths",
    "Usernames",
    "Hostnames",
    "IP addresses",
    "Serials & IDs",
];
pub type Masks = [bool; 5];
pub const DEFAULT: Masks = [true; 5];

/// Discard the entire suspect line rather than attempting to find the end of a secret.
pub fn scrub(s: &str) -> String {
    let s = ANSI.replace_all(s, "");
    let mut key = false;
    let mut continuation = false;
    let mut result = Vec::new();
    for raw in s.lines() {
        let line:String=raw.chars().filter(|c| (!c.is_control() || *c=='\t') &&
            !matches!(*c,'\u{200b}'..='\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')).collect();
        key |= START_KEY.is_match(&line);
        if key || continuation || BLOCK.is_match(&line) || ENV.is_match(&line) || line.len() > 4096
        {
            if result.last().is_none_or(|last| last != "[filtered]") {
                result.push("[filtered]".into());
            }
        } else {
            result.push(line);
        }
        continuation = LABEL.is_match(raw) || (continuation && raw.trim().is_empty());
        if END_KEY.is_match(raw) {
            key = false;
        }
    }
    result.join("\n")
}

#[derive(Default)]
pub struct Privacy {
    user: Option<Regex>,
    home: Option<Regex>,
    host: Option<Regex>,
}

fn literal(value: &str) -> Option<Regex> {
    if value.is_empty() {
        return None;
    }
    RegexBuilder::new(&format!(r"(?:^|\b){}(?:\b|$)", regex::escape(value)))
        .case_insensitive(true)
        .build()
        .ok()
}
impl Privacy {
    pub fn new(user: &str, home: &str, host: &str) -> Self {
        Self {
            user: literal(user),
            home: if home.is_empty() {
                None
            } else {
                Regex::new(&regex::escape(home)).ok()
            },
            host: literal(host),
        }
    }
    pub fn local() -> Self {
        // Personal identifiers are used solely as local search patterns.
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        Self::new(
            &std::env::var("USER").unwrap_or_default(),
            &std::env::var("HOME").unwrap_or_default(),
            host.trim(),
        )
    }
    pub fn clean(&self, input: &str, masks: Masks) -> String {
        let mut s = scrub(input);
        let mut replace = |r: &Regex, what: &str| {
            if r.is_match(&s) {
                s = r.replace_all(&s, what).into_owned();
            }
        };
        if masks[0] {
            if let Some(r) = &self.home {
                replace(r, "[home]");
            }
            replace(&HOME, "[home]");
        }
        if masks[1] {
            if let Some(r) = &self.user {
                replace(r, "[user]");
            }
            replace(&USER, "[user]");
        }
        if masks[2] {
            if let Some(r) = &self.host {
                replace(r, "[host]");
            }
            replace(&HOST, "[host]");
        }
        if masks[4] {
            replace(&SERIAL, "[id]");
        }
        if masks[3] {
            s = IP
                .replace_all(&s, |cap: &regex::Captures| {
                    let v = &cap[0];
                    if !v.contains(':') || v.trim_matches('.').parse::<Ipv6Addr>().is_ok() {
                        "[ip]".to_string()
                    } else {
                        v.to_string()
                    }
                })
                .into_owned();
            s = IPV4.replace_all(&s, "[ip]").into_owned();
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_masks() {
        let p = Privacy::new("alex", "/custom/alex", "box");
        let s="alex at box /custom/alex/game /home/other/file 10.1.1.4 [2001:db8::1] ::1 serial: 98434";
        let out = p.clean(s, DEFAULT);
        for needle in [
            "alex", "box", "custom", "other", "10.1", "db8", "::1", "98434",
        ] {
            assert!(!out.contains(needle), "{out}");
        }
        assert_eq!(p.clean(s, [false; 5]), s);
    }
    #[test]
    fn common_diagnostic_codes_survive() {
        let line="Xbox Game Pass\nCrashes when running a level\nDXVK: VK_ERROR_DEVICE_LOST\nDXGI_ERROR_DEVICE_REMOVED";
        assert_eq!(scrub(line), line);
        assert!(!Privacy::default()
            .clean("ip:192.0.2.1:8000", DEFAULT)
            .contains("192.0.2.1"));
    }
    #[test]
    fn hard_filter_cannot_be_disabled() {
        for s in [
            "Cookie: abc",
            "Running: /game abc",
            "/usr/bin/abc",
            "token:\nabc",
            "HOME: abc",
            "./runner abc",
            "GITHUB_TOKEN=abc",
            "steam -applaunch abc",
            "Bearer abc",
            "https://abc",
            "--auth abc",
            "/usr/bin/game abc",
            "pass\x1b[31mword: abc",
            "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----",
            "foo=abc",
            "MY_VAR: abc",
            "email abc@test.invalid",
        ] {
            assert!(
                !Privacy::default().clean(s, [false; 5]).contains("abc"),
                "{s}"
            );
        }
        assert_eq!(
            scrub("DXVK: device lost\ncrash during loading"),
            "DXVK: device lost\ncrash during loading"
        );
    }
}
