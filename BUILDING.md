# Building and testing

Use Rust and Cargo, a C linker, pkg-config, GTK 3 development files and a graphical Linux session. Development used Rust 1.100.1 and gtk-rs 0.18. The optional pciutils package provides lspci.

## Build from a fresh checkout

```sh
git clone https://github.com/Ibrahim3678/game-compatibility-reporter.git
cd game-compatibility-reporter
cargo fetch --locked
cargo build --release --locked --offline
./target/release/game-compatibility-reporter
```

Cargo fetch requires network access on an empty cache. The app runs offline. The repository contains source and artwork. To build the optional installer, first place the compiled application where the installer can embed it.

```sh
install -Dm755 target/release/game-compatibility-reporter bin/game-compatibility-reporter
cargo build --release --locked --offline --features installer --bin reporter-setup
```

## Packages

For portable x86-64 builds, install binutils, desktop-file-utils, GNU tar and nFPM (tested with 2.49.2). Use bash to run the scripts from the project root. Run `bash packaging/portable.sh` on a compatible baseline system. On newer hosts, set BASE_LIBDIR to a compatible x86-64 directory containing libc.so.6 and ld-linux-x86-64.so.2. Both ELF files must pass the glibc symbol check. Test the resulting files on each target before claiming compatibility.

For Arch, use `bash packaging/build.sh` with base-devel, desktop-file-utils, librsvg and zstd. Use separate output directories for native and portable builds. Regenerate packaging/icons/96.rgba from the 96-pixel PNG after changing the icon. The raw RGBA data avoids a dependency on desktop image loaders at setup time.

The scripts remap the home path in compiler output. Check each artifact for local paths, update the dependency notices whenever the lockfile changes, and generate checksums over the final files.

## Coverage and limits

| Check | Source and scope |
| --- | --- |
| OS and session | PRETTY_NAME from /etc/os-release, kernel release from procfs, machine architecture from uname. Recognized desktop and Wayland/X11 session labels are mapped from the two XDG session hints. Unknown labels are skipped. A rolling release may have no version number. |
| CPU and RAM | /proc/cpuinfo model, physical package/core pairs when present and logical processors. /proc/meminfo total and available memory in GiB. |
| Graphics | Fixed /usr/bin/lspci --version and /usr/bin/lspci -nnk calls. PCI display classes 0300, 0302 and 0380 and reported kernel driver names, in device order. No Vulkan, OpenGL or proprietary driver version probing. |
| Audio | ALSA card headers from /proc/asound/cards. No microphone access, stream enumeration or default output inference. |
| Runtime presence | Executable mode bits at /usr/bin/steam and known Proton directories in ~/.local/share/Steam/steamapps/common. The probes check Proton 11.0, 10.0, 9.0, 8.0 and Proton - Experimental for a proton executable. Names describe directories, not verified builds. No account data, manifests, game lists, custom libraries, Flatpak launchers or launch settings are read. |
| Storage | statvfs available blocks on the chosen directory, converted to GiB. No recursive inspection. |
| Manual fields | Game, launcher, ID and runtime are free text. The app does not detect games, validate compatibility or submit issues. |

System commands use fixed argument arrays, a clean C locale environment, a four-second timeout per invocation and a combined 128 KiB pipe limit. Reads, commands and writes run on workers. Oversized or malformed sources, missing programs and permission problems yield skips or failures. Local filesystem operations can still wait on the OS, especially on a stalled mount. Use local storage.

## Verification

Run from the project directory. The first test command deliberately leaves the display test for the separate private session below.

```sh
cargo fmt --check
cargo clippy --offline --locked --all-targets --release -- -D warnings
cargo test --offline --locked --release
cargo build --offline --locked --release
```

The desktop test uses Xvfb, xauth, coreutils and a temporary fixture executable. It exercises actual GTK controls and the isolated X clipboard. Use a temporary data directory so test selections stay out of your normal recent files.

```sh
test_data=$(mktemp -d)
GDK_BACKEND=x11 GSETTINGS_BACKEND=memory XDG_DATA_HOME="$test_data" GTK_THEME=Adwaita \
  xvfb-run -a -s "-screen 0 1440x960x24" cargo test --release --locked --offline \
  --bin game-compatibility-reporter -- --ignored --nocapture
```

The Linux x86-64 network test installs a seccomp filter on a test thread and its children that kills the process on socket creation or connection. It runs real diagnostics and both exports and tests synthetic sensitive variables. The scope excludes the desktop toolkit, OS services and arbitrary selected programs. Other tests exercise mocked PCI output, missing inputs, escaping, file permissions, timeouts, stopping, output limits, redaction and preview equality.


## Scope of verification

The portable 0.1.1 baseline was tested on isolated Ubuntu 22.04, Debian 12 and Fedora 43 runtime filesystems sharing the host kernel. Tests opened the graphical installer and app under Xvfb, checked the installed files, and verified removal. Local dpkg and RPM tests used disposable databases with dependencies already present. These checks did not cover complete desktop installations, online dependency resolution or real game launches. The 0.1.2 release repackages the same diagnostic behavior with license notices and private build paths remapped. See the release notes for the checks repeated for this release.
