//! Standalone GTK installer. The app and icons are embedded at package build time.
#[path = "../src/logo.rs"]
mod logo;
use gtk::{gdk, glib, prelude::*, Align, Box as Panel, Orientation, Window};
use std::{
    env, fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const ID: &str = "game-compatibility-reporter";
const NAME: &str = "Game Compatibility Reporter";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const APP: &[u8] = include_bytes!("../bin/game-compatibility-reporter");
const DESKTOP: &str = include_str!("game-compatibility-reporter.desktop");
const SVG: &[u8] = include_bytes!("game-compatibility-reporter.svg");
macro_rules! pngs {
    ($($size:literal),*) => {
        &[$(($size,include_bytes!(concat!("icons/",stringify!($size),".png")) as &[u8])),*]
    };
}
const ICONS: &[(u32, &[u8])] = pngs![16, 22, 24, 32, 48, 64, 96, 128, 256, 512];

struct File {
    path: PathBuf,
    data: std::borrow::Cow<'static, [u8]>,
    mode: u32,
}

struct Package {
    files: Vec<File>,
    share: PathBuf,
}

fn quoted(path: &Path) -> Result<String, String> {
    let s = path
        .to_str()
        .ok_or("The installation path must be valid UTF-8.")?;
    if s.chars().any(char::is_control) {
        return Err("Unsupported installation path.".into());
    }
    let mut result = String::from("\"");
    for ch in s.chars() {
        match ch {
            '%' => result.push_str("%%"),
            '\\' => result.push_str("\\\\\\\\"),
            '"' | '$' | '\x60' => {
                result.push_str("\\\\");
                result.push(ch);
            }
            _ => result.push(ch),
        }
    }
    result.push('"');
    Ok(result)
}

impl Package {
    fn new() -> Result<Self, String> {
        // SAFETY: geteuid has no arguments or pointer requirements.
        if unsafe { libc::geteuid() } == 0 {
            return Err("Run setup as your normal desktop user without sudo.".into());
        }
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or("An absolute HOME directory is required.")?;
        let share = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"));
        let exe = home.join(".local/bin").join(ID);
        let desktop = DESKTOP.replace(&format!("Exec={ID}"), &format!("Exec={}", quoted(&exe)?));
        let mut files = vec![File {
            path: exe,
            data: APP.into(),
            mode: 0o755,
        }];
        for (name, data) in [
            ("LICENSE", include_bytes!("../LICENSE").as_slice()),
            (
                "THIRD_PARTY_NOTICES.txt",
                include_bytes!("../THIRD_PARTY_NOTICES.txt").as_slice(),
            ),
            ("USAGE.md", include_bytes!("../USAGE.md").as_slice()),
        ] {
            files.push(File {
                path: share.join("doc").join(ID).join(name),
                data: data.into(),
                mode: 0o644,
            });
        }
        let icons = share.join("icons/hicolor");
        for &(size, data) in ICONS {
            files.push(File {
                path: icons.join(format!("{size}x{size}/apps/{ID}.png")),
                data: data.into(),
                mode: 0o644,
            });
        }
        files.push(File {
            path: icons.join(format!("scalable/apps/{ID}.svg")),
            data: SVG.into(),
            mode: 0o644,
        });
        files.push(File {
            path: share.join(format!("applications/{ID}.desktop")),
            data: desktop.into_bytes().into(),
            mode: 0o644,
        });
        Ok(Self { files, share })
    }

    fn installed(&self) -> Result<Vec<bool>, String> {
        self.files.iter().map(|f|{
            let stat=match fs::symlink_metadata(&f.path){
                Ok(m)=>m,
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(false),
                Err(e)=>return Err(format!("{} — {e}",f.path.display()))
            };
            if !stat.is_file() || stat.len()!=f.data.len() as u64 || fs::read(&f.path).map_err(|e|e.to_string())?!=f.data.as_ref(){
                return Err(format!("A different or modified file exists at {}. Setup has left it untouched. Move it aside or use the installer that created it.",f.path.display()));
            }
            Ok(true)
        }).collect()
    }

    fn refresh(&self) {
        for (cmd, args, path) in [
            (
                "/usr/bin/update-desktop-database",
                &["-q"][..],
                "applications",
            ),
            (
                "/usr/bin/gtk-update-icon-cache",
                &["-q", "-f", "-t"][..],
                "icons/hicolor",
            ),
        ] {
            let dir = self.share.join(path);
            if dir.is_dir()
                && Path::new(cmd).exists()
                && !Command::new(cmd)
                    .args(args)
                    .arg(dir)
                    .status()
                    .is_ok_and(|s| s.success())
            {
                eprintln!("Could not refresh {path}. Your launcher may need to be reopened.");
            }
        }
    }

    fn apply(&self, remove: bool) -> Result<(), String> {
        let existing = self.installed()?;
        if remove {
            for (f, found) in self.files.iter().zip(existing).rev() {
                if found {
                    fs::remove_file(&f.path).map_err(|e| format!("{} — {e}", f.path.display()))?;
                }
            }
        } else {
            let mut pending = Vec::new();
            for (f, found) in self.files.iter().zip(existing) {
                if found
                    && fs::metadata(&f.path).is_ok_and(|m| m.permissions().mode() & 0o777 == f.mode)
                {
                    continue;
                }
                let dir = f.path.parent().ok_or("Invalid target directory")?;
                let fail = |e| format!("{} — {e}", f.path.display());
                fs::create_dir_all(dir).map_err(fail)?;
                let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(fail)?;
                temp.write_all(&f.data).map_err(fail)?;
                temp.as_file()
                    .set_permissions(fs::Permissions::from_mode(f.mode))
                    .map_err(fail)?;
                temp.as_file().sync_all().map_err(fail)?;
                pending.push((temp, &f.path, found));
            }
            for (temp, path, found) in pending {
                if found {
                    temp.persist(path)
                } else {
                    temp.persist_noclobber(path)
                }
                .map_err(|e| format!("{} — {e}", path.display()))?;
            }
        }
        self.refresh();
        Ok(())
    }

    fn check(&self) -> Result<(), String> {
        if self.installed()?.iter().all(|present| *present)
            && fs::metadata(&self.files[0].path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
        {
            println!(
                "{NAME} {VERSION} verified · {} files · {}",
                self.files.len(),
                self.files[0].path.display()
            );
            Ok(())
        } else {
            Err("Installation is absent or incomplete. Run setup to install or repair it.".into())
        }
    }

    fn gui(&self) -> Result<(), String> {
        gtk::init()
            .map_err(|_| "No display. Use --install, --check or --uninstall in a terminal.")?;
        glib::set_application_name("Game Compatibility Reporter Setup");
        let css = gtk::CssProvider::new();
        css.load_from_data(include_bytes!("setup.css"))
            .map_err(|e| e.to_string())?;
        gtk::StyleContext::add_provider_for_screen(
            &gdk::Screen::default().ok_or("No screen")?,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let win = Window::new(gtk::WindowType::Toplevel);
        win.set_title("Game Compatibility Reporter Setup");
        win.set_position(gtk::WindowPosition::Center);
        win.set_default_size(510, 345);
        win.set_resizable(false);
        let logo = logo::icon();
        win.set_icon(Some(&logo));
        let layout = Panel::new(Orientation::Vertical, 12);
        layout.set_border_width(28);
        win.add(&layout);
        let top = Panel::new(Orientation::Horizontal, 14);
        let title = Panel::new(Orientation::Vertical, 5);
        title.set_valign(Align::Center);
        top.add(&gtk::Image::from_pixbuf(Some(&logo)));
        top.add(&title);
        layout.add(&top);
        let label = |text: &str, class: &str| {
            let l = gtk::Label::new(Some(text));
            l.set_xalign(0.);
            l.set_line_wrap(true);
            l.set_line_wrap_mode(gtk::pango::WrapMode::WordChar);
            l.set_max_width_chars(47);
            l.style_context().add_class(class);
            l
        };
        title.add(&label(&format!("LINUX   /   VERSION {VERSION}"), "version"));
        title.add(&label(NAME, "title"));
        let status = label("", "status");
        layout.add(&status);
        let detail = label("", "detail");
        layout.pack_start(&detail, true, true, 0);
        let buttons = Panel::new(Orientation::Horizontal, 10);
        layout.add(&buttons);
        let cancel = gtk::Button::with_label("Close");
        let uninstall = gtk::Button::with_label("Uninstall");
        let go = gtk::Button::with_label("Install");
        go.style_context().add_class("primary");
        buttons.pack_start(&cancel, false, false, 0);
        buttons.pack_end(&go, false, false, 0);
        buttons.pack_end(&uninstall, false, false, 0);
        let loop_ = glib::MainLoop::new(None, false);
        let stop = loop_.clone();
        cancel.connect_clicked(move |_| stop.quit());
        let stop = loop_.clone();
        win.connect_delete_event(move |_, _| {
            stop.quit();
            glib::Propagation::Stop
        });
        let remove = std::rc::Rc::new(std::cell::Cell::new(false));
        let flag = remove.clone();
        let stop = loop_.clone();
        uninstall.connect_clicked(move |_| {
            flag.set(true);
            stop.quit();
        });
        let pressed = std::rc::Rc::new(std::cell::Cell::new(false));
        let flag = pressed.clone();
        let stop = loop_.clone();
        go.connect_clicked(move |_| {
            flag.set(true);
            stop.quit();
        });
        win.show_all();
        match self.installed() {
            Ok(found) => {
                let present = found.iter().any(|v| *v);
                uninstall.set_visible(present);
                status.set_text(if present {
                    "Manage your installation"
                } else {
                    "Install for this user"
                });
                if present {
                    go.set_label("Repair");
                }
                detail.set_text(&format!("Add the app and its icon to your launcher. No administrator password or download is needed.\n\n{}",self.files[0].path.display()));
            }
            Err(msg) => {
                status.set_text("Setup stopped");
                detail.set_text(&msg);
                go.hide();
                uninstall.hide();
            }
        }
        loop_.run();
        let removing = remove.get();
        if removing {
            let d = gtk::MessageDialog::new(
                Some(&win),
                gtk::DialogFlags::MODAL,
                gtk::MessageType::Question,
                gtk::ButtonsType::None,
                "Uninstall Game Compatibility Reporter?",
            );
            d.set_secondary_text(Some("Remove the local app, launcher and icons. Your exported reports will stay in place."));
            d.add_buttons(&[
                ("Cancel", gtk::ResponseType::Cancel),
                ("Uninstall", gtk::ResponseType::Accept),
            ]);
            d.set_default_response(gtk::ResponseType::Cancel);
            let answer = d.run();
            d.close();
            if answer != gtk::ResponseType::Accept {
                return Ok(());
            }
        } else if !pressed.get() {
            return Ok(());
        }
        pressed.set(false);
        uninstall.hide();
        match self.apply(removing) {
            Ok(()) if removing => {
                status.set_text("Uninstalled");
                detail.set_text("The application, launcher and icons have been removed.");
                go.hide();
            }
            Ok(()) => {
                status.set_text("Ready to use");
                detail.set_text("Open Game Compatibility Reporter from your application launcher. Run this installer again to repair or remove the app.");
                go.set_label("Open app");
            }
            Err(msg) => {
                status.set_text("Could not complete setup");
                detail.set_text(&msg);
                go.hide();
            }
        }
        loop_.run();
        if pressed.get() {
            Command::new(&self.files[0].path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let pkg = Package::new()?;
    match args.as_slice() {
        [] => pkg.gui(),
        [arg] if arg == "--check" => pkg.check(),
        [arg] if arg == "--install" => {
            pkg.apply(false)?;
            pkg.check()
        }
        [arg] if arg == "--uninstall" => {
            pkg.apply(true)?;
            println!("Removed {NAME} for this user.");
            Ok(())
        }
        _ => Err(
            "Run without options for graphical setup, or choose --install, --check or --uninstall."
                .into(),
        ),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
