#[cfg(test)]
mod desktop_test;
mod logo;
mod widgets;
use game_compatibility_reporter::{
    collect,
    privacy::{self, Masks, Privacy},
    process::{self, Local},
    report::{self, Field, Format, Report, Status, GAME},
};
use gtk::{prelude::*, Align, Box as B, *};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::Duration,
};
use widgets::*;

const PAGES: [(&str, &str); 4] = [
    ("computer", "System info"),
    ("applications-games", "Add a game"),
    ("utilities-terminal", "Capture launch output"),
    ("document-print-preview", "Review report"),
];
struct App {
    win: Window,
    body: B,
    side: B,
    nav: Vec<Button>,
    export: Button,
    notice: Label,
    page: Cell<usize>,
    report: RefCell<Report>,
    folder: RefCell<Option<PathBuf>>,
    pending: RefCell<Option<Field>>,
    privacy: Privacy,
    masks: Cell<Masks>,
    format: Cell<Format>,
    cancel: Arc<AtomicBool>,
    busy: Cell<bool>,
    capturing: Cell<bool>,
}

fn main() {
    glib::set_prgname(Some("game-compatibility-reporter"));
    glib::set_application_name("Game Compatibility Reporter");
    if gtk::init().is_err() {
        eprintln!("A graphical desktop is required. Start the app in a Wayland or X11 session.");
        std::process::exit(1);
    }
    let app = App::new();
    app.win.show_all();
    app.show_page(0);
    gtk::main();
}

impl App {
    fn new() -> Rc<Self> {
        let css = CssProvider::new();
        css.load_from_data(include_bytes!("style.css"))
            .expect("Valid application style");
        StyleContext::add_provider_for_screen(
            &gdk::Screen::default().unwrap(),
            &css,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let win = Window::new(WindowType::Toplevel);
        win.set_title("Game Compatibility Reporter");
        win.set_default_size(1060, 700);
        win.set_position(WindowPosition::Center);
        win.set_icon_name(Some("game-compatibility-reporter"));
        win.set_icon(Some(&logo::icon()));
        class(&win, "reporter");
        let shell = row(0);
        win.add(&shell);
        let panel = col(0);
        class(&panel, "sidebar");
        add(&shell, &panel);
        let side = col(5);
        pad(&side, 14, 24);
        add(&panel, &side);
        side.set_vexpand(true);
        panel.set_child_packing(&side, true, true, 0, PackType::Start);
        let brand = row(9);
        pad(&brand, 9, 4);
        add(&brand, &artwork(true));
        add(&brand, &label("Game Compatibility\nReporter", "brand"));
        add(&side, &brand);
        let section = label("WORKSPACE", "kicker");
        section.set_margin_top(30);
        section.set_margin_bottom(7);
        add(&side, &section);
        let nav = PAGES
            .iter()
            .map(|(i, s)| {
                let b = button(i, s, "nav");
                add(&side, &b);
                b
            })
            .collect();
        let export = button("document-save-as", "Export report", "nav");
        add(&side, &export);
        fill(&side, &col(0));
        let demo = button("view-grid", "Load demo data", "nav");
        add(&side, &demo);
        let clear = button("user-trash", "Clear collected data", "nav");
        add(&side, &clear);
        line(&side);
        let foot = row(8);
        pad(&foot, 12, 12);
        add(&foot, &icon("security-high"));
        add(
            &foot,
            &label(
                concat!("Local only    ·    v", env!("CARGO_PKG_VERSION")),
                "fine",
            ),
        );
        add(&side, &foot);
        let outer = col(12);
        pad(&outer, 30, 23);
        fill(&shell, &outer);
        let notice = wrap("", "notice");
        add(&outer, &notice);
        let body = col(16);
        fill(&outer, &body);
        let a = Rc::new(Self {
            win,
            body,
            side,
            nav,
            export,
            notice,
            page: Cell::new(0),
            report: RefCell::new(Report::default()),
            folder: RefCell::default(),
            pending: RefCell::default(),
            privacy: Privacy::local(),
            masks: Cell::new(privacy::DEFAULT),
            format: Cell::new(Format::Markdown),
            cancel: Arc::new(AtomicBool::new(false)),
            busy: Cell::new(false),
            capturing: Cell::new(false),
        });
        for (idx, b) in a.nav.iter().enumerate() {
            a.click(b, move |a| a.show_page(idx));
        }
        a.click(&a.export,|a|{
            if a.page.get()!=3{a.show_page(3);a.message("Check the complete preview below, then choose Export report to save this format.");}
            else{a.export_file();}
        });
        a.click(&clear,|a|{
            if ask(&a.win,"Clear this report?","Removes all fields, previews and selections from the app. Files and clipboard history are unchanged.","Clear data"){a.reset(false);}
        });
        a.click(&demo, |a| {
            if ask(
                &a.win,
                "Explore a sample report?",
                "This replaces the current draft with fictional data. No diagnostics will run.",
                "Load demo",
            ) {
                a.reset(true);
            }
        });
        let weak = Rc::downgrade(&a);
        a.win.connect_delete_event(move |_, _| {
            if let Some(a) = weak.upgrade() {
                if a.capturing.get() {
                    a.cancel.store(true, Ordering::Relaxed);
                    a.win.hide();
                    glib::timeout_add_local(Duration::from_millis(50), move || {
                        if a.capturing.get() {
                            return glib::ControlFlow::Continue;
                        }
                        gtk::main_quit();
                        glib::ControlFlow::Break
                    });
                    return glib::Propagation::Stop;
                }
            }
            gtk::main_quit();
            glib::Propagation::Proceed
        });
        a
    }
    fn click(self: &Rc<Self>, b: &Button, f: impl Fn(&Rc<Self>) + 'static) {
        let weak = Rc::downgrade(self);
        b.connect_clicked(move |_| {
            if let Some(a) = weak.upgrade() {
                f(&a);
            }
        });
    }
    fn reset(self: &Rc<Self>, demo: bool) {
        self.folder.take();
        self.pending.take();
        self.masks.set(privacy::DEFAULT);
        self.format.set(Format::Markdown);
        let mut r = Report {
            demo,
            ..Report::default()
        };
        if demo {
            for (i, v) in [
                "Orbit Courier",
                "Sample store",
                "123456",
                "Example runtime",
                "Audio cuts out after resuming from pause.",
            ]
            .iter()
            .enumerate()
            {
                r.game[i] = Field::manual(GAME[i], v, "Demo");
            }
            for (i, v) in [
                "Example Linux 1.0",
                "6.10.0",
                "x86_64",
                "GNOME",
                "Wayland",
                "Example CPU",
                "6 physical · 12 logical",
                "16 GiB total · 8 GiB available",
                "3.12.0",
                "Sample GPU",
                "example",
                "Sample audio",
                "Executable present",
                "Tool not found",
                "No game folder selected",
            ]
            .iter()
            .enumerate()
            {
                r.system[i] = Field::new(
                    collect::SOURCES[i].0,
                    match i {
                        13 => Status::Failed,
                        14 => Status::Skipped,
                        _ => Status::Succeeded,
                    },
                    *v,
                    "Demo",
                );
            }
            r.launch_output = Field::manual(
                "Launch output",
                "Loading /home/demo/game\nAudio backend disconnected at 192.0.2.7",
                "Demo",
            );
        }
        self.report.replace(r);
        self.show_page(0);
    }

    fn message(&self, msg: &str) {
        self.notice.set_text(msg);
        self.notice.set_visible(!msg.is_empty());
    }
    fn show_page(self: &Rc<Self>, idx: usize) {
        if self.busy.get() {
            return;
        }
        self.page.set(idx);
        self.message("");
        for child in self.body.children() {
            self.body.remove(&child);
        }
        for (i, b) in self.nav.iter().enumerate() {
            if i == idx {
                class(b, "selected");
            } else {
                b.style_context().remove_class("selected");
            }
        }
        let head = row(12);
        add(&self.body, &head);
        let title = [
            "System overview",
            "Game details",
            "Launch output",
            "Review report",
        ][idx];
        fill(&head, &label(title, "title"));
        if self.report.borrow().demo {
            add(&head, &badge("Demo data", "warn"));
        }
        add(
            &head,
            &if self.masks.get() == privacy::DEFAULT {
                badge("Privacy filters on", "good")
            } else {
                badge("Some data revealed", "warn")
            },
        );
        match idx {
            0 => self.system(),
            1 => self.game(),
            2 => self.launch(),
            _ => self.review(),
        }
        self.body.show_all();
    }
    fn next(self: &Rc<Self>, b: &B, idx: usize) {
        let next = button("go-next", PAGES[idx].1, "primary");
        self.click(&next, move |a| a.show_page(idx));
        add(b, &next);
    }
    fn busy(&self, value: bool) {
        self.busy.set(value);
        self.side.set_sensitive(!value);
    }
    fn error(&self, msg: &str) {
        let d = MessageDialog::new(
            Some(&self.win),
            DialogFlags::MODAL,
            MessageType::Error,
            ButtonsType::None,
            "Could not complete this action",
        );
        d.set_secondary_text(Some(msg));
        d.add_buttons(&[
            ("Copy error", ResponseType::Apply),
            ("Close", ResponseType::Close),
        ]);
        if d.run() == ResponseType::Apply {
            copy(msg);
        }
        d.close();
    }
    fn system(self: &Rc<Self>) {
        let r = self.report.borrow();
        let done = r.system[..14].iter().any(|f| f.value != "Not collected");
        let n = r.system.len();
        let success = r
            .system
            .iter()
            .filter(|f| f.status == Status::Succeeded)
            .count();
        let errors = r
            .system
            .iter()
            .filter(|f| f.status == Status::Failed)
            .map(|f| {
                format!(
                    "{} · {} · {}",
                    f.name,
                    f.method,
                    self.privacy.clean(&f.value, privacy::DEFAULT)
                )
            })
            .collect::<Vec<_>>();
        let hero = row(4);
        class(&hero, "hero");
        add(&self.body, &hero);
        let left = col(8);
        pad(&left, 23, 18);
        fill(&hero, &left);
        let title = wrap(
            if done {
                "System summary"
            } else {
                "Start a compatibility report"
            },
            "heading",
        );
        add(&left, &title);
        let desc = if done {
            format!(
                "{success} succeeded   ·   {} failed   ·   {} skipped",
                errors.len(),
                n - success - errors.len()
            )
        } else {
            "Run 15 read-only checks on this computer.".into()
        };
        let hint = wrap(&desc, "fine");
        add(&left, &hint);
        let bar = ProgressBar::new();
        bar.set_no_show_all(true);
        add(&left, &bar);
        let collect = button("view-refresh", "Collect system info", "");
        collect.set_margin_top(5);
        collect.set_halign(Align::Start);
        add(&left, &collect);
        add(&hero, &artwork(false));
        let header = row(9);
        fill(&header, &label("Diagnostic checks", "heading"));
        add(&header, &label("Select a group for details", "fine"));
        add(&self.body, &header);
        let groups = col(0);
        class(&groups, "card");
        groups.set_valign(Align::Start);
        let scroller = scroll(&groups, 120);
        fill(&self.body, &scroller);
        let display = r.sanitized(&self.privacy, self.masks.get());
        for (icon_name, name, summary, range) in [
            (
                "computer",
                "Operating system",
                "Distribution, kernel, architecture and session",
                0..5,
            ),
            (
                "preferences-system",
                "Processor & memory",
                "CPU model, core count and RAM",
                5..8,
            ),
            (
                "video-display",
                "Graphics & audio",
                "PCI tool, GPU, kernel driver and audio devices",
                8..12,
            ),
            (
                "applications-games",
                "Gaming runtimes",
                "Steam launcher and Proton executables",
                12..14,
            ),
            (
                "drive-harddisk",
                "Game storage",
                "Available space in the selected folder",
                14..15,
            ),
        ] {
            if range.start != 0 {
                line(&groups);
            }
            let fields = &display.system[range];
            let b = Button::new();
            class(&b, "row");
            let inner = row(13);
            b.add(&inner);
            let tile = icon(icon_name);
            class(&tile, "tile");
            tile.set_size_request(36, 36);
            tile.set_valign(Align::Center);
            add(&inner, &tile);
            let desc = col(3);
            add(&desc, &label(name, "strong"));
            let summary = if fields[0].status == Status::Succeeded {
                fields
                    .iter()
                    .filter(|f| f.status == Status::Succeeded && f.name != "PCI tool version")
                    .take(2)
                    .map(|f| f.value.lines().next().unwrap_or(""))
                    .collect::<Vec<_>>()
                    .join("  ·  ")
            } else {
                summary.to_string()
            };
            let subtitle = label(&summary, "fine");
            subtitle.set_ellipsize(pango::EllipsizeMode::End);
            subtitle.set_max_width_chars(25);
            add(&desc, &subtitle);
            fill(&inner, &desc);
            let failed = fields.iter().filter(|f| f.status == Status::Failed).count();
            let skipped = fields
                .iter()
                .filter(|f| f.status == Status::Skipped)
                .count();
            let (text, c) = if fields.iter().all(|f| f.value == "Not collected") {
                ("Not run".into(), "")
            } else if failed > 0 {
                (format!("{failed} failed"), "bad")
            } else if skipped > 0 {
                (format!("{skipped} skipped"), "warn")
            } else {
                (format!("{} passed", fields.len()), "good")
            };
            add(&inner, &badge(&text, c));
            let arrow = icon("pan-end");
            add(&inner, &arrow);
            if let Some(o) = b.accessible() {
                o.set_name(&format!("{name} · {text} · Toggle details"));
            }
            add(&groups, &b);
            let detail = col(7);
            class(&detail, "detail");
            for f in fields {
                let line = row(8);
                add(&line, &label(f.name, "strong"));
                fill(&line, &wrap(&f.value, "muted"));
                add(
                    &line,
                    &badge(
                        f.status.label(),
                        match f.status {
                            Status::Succeeded => "good",
                            Status::Failed => "bad",
                            Status::Skipped => "",
                        },
                    ),
                );
                add(&detail, &line);
                add(&detail, &wrap(f.method, "fine"));
            }
            let reveal = Revealer::new();
            reveal.add(&detail);
            add(&groups, &reveal);
            b.connect_clicked(move |_| {
                let open = !reveal.reveals_child();
                reveal.set_reveal_child(open);
                arrow.set_widget_name(if open { "pan-down" } else { "pan-end" });
                arrow.queue_draw();
            });
        }
        let foot = row(8);
        add(&self.body, &foot);
        let errs = button("edit-copy", "Copy errors", "flat");
        errs.set_sensitive(!errors.is_empty());
        add(&foot, &errs);
        self.click(&errs, move |a| {
            copy(&errors.join("\n"));
            a.message("Diagnostic errors copied.");
        });
        fill(&foot, &col(0));
        self.next(&foot, 1);
        self.click(&collect, move |a| {
            if a.report.borrow().demo {
                a.message("Clear collected data to leave the demo before running checks.");
                return;
            }
            a.busy(true);
            foot.set_sensitive(false);
            a.body.set_sensitive(false);
            title.set_text("Checking this computer…");
            hint.set_text("Starting checks…");
            bar.show();
            let path = a.folder.borrow().clone();
            let (tx, rx) = mpsc::channel();
            let started = report::now();
            std::thread::spawn(move || {
                collect::collect(&Local, path.as_deref(), |f| {
                    let _ = tx.send(f);
                })
            });
            let (a, bar, hint) = (a.clone(), bar.clone(), hint.clone());
            let mut results = Vec::new();
            glib::timeout_add_local(Duration::from_millis(35), move || {
                match rx.try_recv() {
                    Ok(f) => {
                        hint.set_text(&format!("{} of {n}   ·   {}", results.len() + 1, f.name));
                        results.push(f);
                        bar.set_fraction(results.len() as f64 / n as f64);
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                    Err(mpsc::TryRecvError::Disconnected) => {
                        let complete = results.len() == n;
                        if complete {
                            let mut r = a.report.borrow_mut();
                            r.system = std::mem::take(&mut results);
                            r.collected_at_utc = started.clone();
                        }
                        a.busy(false);
                        a.body.set_sensitive(true);
                        a.show_page(0);
                        if !complete {
                            a.error("Collection ended early. Your prior results were retained.");
                        }
                        return glib::ControlFlow::Break;
                    }
                }
                glib::ControlFlow::Continue
            });
        });
    }

    fn game(self: &Rc<Self>) {
        let content = col(16);
        fill(&self.body, &scroll(&content, 180));
        let card = card(&content, 12);
        add(&card, &label("Game & launcher", "heading"));
        add(&card,&wrap("All fields are optional. Changes stay in memory until you clear the report or close the app.","muted"));
        let grid = Grid::new();
        grid.set_column_spacing(18);
        grid.set_row_spacing(12);
        grid.set_column_homogeneous(true);
        add(&card, &grid);
        for (i, placeholder) in [
            "Game name",
            "e.g. Steam or standalone",
            "Optional numeric or store ID",
            "e.g. Proton Experimental",
        ]
        .iter()
        .enumerate()
        {
            let block = col(6);
            let l = label(GAME[i], "strong");
            add(&block, &l);
            let e = Entry::new();
            e.set_max_length(256);
            e.set_placeholder_text(Some(placeholder));
            l.set_mnemonic_widget(Some(&e));
            if let Some(o) = e.accessible() {
                o.set_name(GAME[i]);
            }
            let f = &self.report.borrow().game[i];
            if f.status == Status::Succeeded {
                e.set_text(&f.value);
            }
            let a = self.clone();
            e.connect_changed(move |e| {
                a.report.borrow_mut().game[i] = Field::manual(GAME[i], &e.text(), "Manual entry")
            });
            add(&block, &e);
            grid.attach(&block, i as i32 % 2, i as i32 / 2, 1, 1);
        }
        add(&card, &label("Issue description", "strong"));
        add(&card,&wrap("What happened, what did you expect, and how can someone reproduce it? Leave out commands and personal information.","fine"));
        let f = &self.report.borrow().game[4];
        let issue = editor(
            &card,
            if f.status == Status::Succeeded {
                &f.value
            } else {
                ""
            },
            true,
            96,
            false,
        );
        if let Some(o) = issue.accessible() {
            o.set_name(GAME[4]);
        }
        let a = self.clone();
        issue.buffer().unwrap().connect_changed(move |buf| {
            let mut text = contents(buf);
            if text.len() > 16384 {
                let mut end = 16384;
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                text.truncate(end);
                buf.delete(
                    &mut buf.iter_at_offset(text.chars().count() as i32),
                    &mut buf.end_iter(),
                );
                a.message("Issue shortened to fit the 16 KiB limit.");
            }
            a.report.borrow_mut().game[4] = Field::manual(GAME[4], &text, "Manual entry");
        });
        line(&card);
        add(&card, &label("Game folder", "strong"));
        add(
            &card,
            &wrap(
                "Used only to check free space. The folder path stays out of your report.",
                "fine",
            ),
        );
        let folder = row(8);
        add(&card, &folder);
        let choose_dir = button("folder-open", "Choose folder", "");
        add(&folder, &choose_dir);
        let selected = self.folder.borrow().is_some();
        fill(
            &folder,
            &wrap(
                if selected {
                    "Folder selected"
                } else {
                    "No folder selected"
                },
                "muted",
            ),
        );
        let remove = button("edit-clear", "Remove", "flat");
        remove.set_sensitive(selected);
        add(&folder, &remove);
        self.click(&remove, |a| {
            a.folder.take();
            a.report.borrow_mut().system[14] = collect::disk(None);
            a.show_page(1);
        });
        self.click(&choose_dir, |a| {
            if a.report.borrow().demo {
                a.message("Clear the demo before choosing a real folder.");
                return;
            }
            if let Some(p) = choose(
                &a.win,
                FileChooserAction::SelectFolder,
                "Choose game folder",
                "",
            ) {
                let (tx, rx) = mpsc::channel();
                a.busy(true);
                a.body.set_sensitive(false);
                a.message("Reading available disk space…");
                let path = p.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(collect::disk(Some(&path)));
                });
                let a = a.clone();
                glib::timeout_add_local(Duration::from_millis(40), move || {
                    match rx.try_recv() {
                        Ok(f) => {
                            a.folder.replace(Some(p.clone()));
                            let mut r = a.report.borrow_mut();
                            if r.system[0].value == "Not collected" {
                                r.collected_at_utc = report::now();
                            }
                            r.system[14] = f;
                        }
                        Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                        Err(_) => a.error("Could not check folder"),
                    }
                    a.busy(false);
                    a.body.set_sensitive(true);
                    a.show_page(1);
                    a.message(&a.report.borrow().system[14].value);
                    glib::ControlFlow::Break
                });
            }
        });
        let foot = row(8);
        add(&self.body, &foot);
        fill(&foot, &col(0));
        self.next(&foot, 2);
        self.next(&foot, 3);
    }
    fn launch(self: &Rc<Self>) {
        let body = col(12);
        fill(&self.body, &body);
        let info = card(&body, 10);
        add(&info, &label("Choose a source", "heading"));
        add(&info,&wrap("Open a UTF-8 text log or start one trusted executable without arguments. Review the filtered text before including it. Maximum 128 KiB.","muted"));
        let tools = row(10);
        add(&info, &tools);
        let load = button("document-open", "Select log file", "primary");
        let run = button("media-playback-start", "Capture launch output", "");
        add(&tools, &load);
        add(&tools, &run);
        self.click(&load, |a| a.source(false));
        self.click(&run, |a| a.source(true));
        let heading = row(10);
        add(&body, &heading);
        let preview = self.pending.borrow().clone();
        let included = self.report.borrow().launch_output.clone();
        let f = preview.as_ref().unwrap_or(&included);
        let has = f.status == Status::Succeeded;
        fill(&heading, &label("Output preview", "heading"));
        add(
            &heading,
            &if preview.is_some() {
                badge("Awaiting confirmation", "warn")
            } else if has {
                badge("Included", "good")
            } else {
                badge("Not included", "")
            },
        );
        let clean = if has {
            self.privacy.clean(&f.value, self.masks.get())
        } else {
            "Select a source to preview its output here.".into()
        };
        editor(&body, &clean, false, 100, true);
        add(&body,&wrap("Suspected secrets and commands are filtered. Review for names, game chat and identifiers the filters may miss. Confirming replaces any previously included output.","fine"));
        let actions = row(8);
        add(&self.body, &actions);
        if preview.is_some() {
            let discard = button("user-trash", "Discard", "flat");
            add(&actions, &discard);
            self.click(&discard, |a| {
                a.pending.take();
                a.show_page(2);
            });
            fill(&actions, &col(0));
            let accept = button("list-add", "Include output", "primary");
            add(&actions, &accept);
            self.click(&accept, |a| {
                if let Some(v) = a.pending.take() {
                    a.report.borrow_mut().launch_output = v;
                }
                a.show_page(2);
            });
        } else {
            if has {
                let remove = button("user-trash", "Remove output", "flat");
                add(&actions, &remove);
                self.click(&remove, |a| {
                    a.report.borrow_mut().launch_output =
                        Field::manual("Launch output", "", "No source selected");
                    a.show_page(2);
                });
            }
            fill(&actions, &col(0));
            self.next(&actions, 3);
        }
    }
    fn source(self: &Rc<Self>, run: bool) {
        if self.report.borrow().demo {
            self.message("Clear the demo before using a real source.");
            return;
        }
        let title = if run {
            "Select a trusted executable"
        } else {
            "Choose a local text log"
        };
        let Some(path) = choose(&self.win, FileChooserAction::Open, title, "") else {
            return;
        };
        if run {
            let Some(name) = path.to_str() else {
                self.error("Select an executable with a readable UTF-8 path.");
                return;
            };
            if name.chars().any(char::is_control) {
                self.error("Unsupported filename.");
                return;
            }
            if !ask(&self.win,"Start this program?",&format!("Executable: {name}\nArguments: none\n\nRuns with your permissions and a limited desktop environment. Working folder: executable directory. It may change files or go online. Only use a trusted program. Its stdout and stderr pipes are captured, including any inherited by children. Stop, 60 seconds or 128 KiB terminates the selected process and discards the output. Children may keep running."),"Start capture"){return;}
        }
        self.read_source(path, run);
    }
    fn read_source(self: &Rc<Self>, path: PathBuf, run: bool) {
        self.busy(true);
        self.capturing.set(run);
        self.cancel.store(false, Ordering::Relaxed);
        let cancel = self.cancel.clone();
        for w in self.body.children() {
            self.body.remove(&w);
        }
        let box_ = card(&self.body, 12);
        add(
            &box_,
            &label(
                if run {
                    "Capturing stdout and stderr…"
                } else {
                    "Reading selected log…"
                },
                "heading",
            ),
        );
        let stop = button("media-playback-stop", "Stop", "primary");
        add(&box_, &stop);
        let flag = cancel.clone();
        stop.connect_clicked(move |b| {
            flag.store(true, Ordering::Relaxed);
            b.set_sensitive(false);
        });
        self.body.show_all();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = if run {
                process::execute(
                    process::launch_command(&path),
                    Duration::from_secs(60),
                    &cancel,
                )
                .map(|out| {
                    format!(
                        "Exit status: {}\n\nstdout\n{}\n\nstderr\n{}",
                        out.exit
                            .map_or_else(|| "interrupted".into(), |n| n.to_string()),
                        privacy::scrub(&out.stdout),
                        privacy::scrub(&out.stderr)
                    )
                })
            } else {
                process::read_text(&path, process::LIMIT).map(|s| privacy::scrub(&s))
            };
            let _ = tx.send(result);
        });
        let a = self.clone();
        glib::timeout_add_local(Duration::from_millis(40), move || {
            let result = if !run && a.cancel.load(Ordering::Relaxed) {
                Err("Stopped. New output discarded.".into())
            } else {
                match rx.try_recv() {
                    Ok(r) => r,
                    Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(_) => Err("Source unavailable".into()),
                }
            };
            a.capturing.set(false);
            a.busy(false);
            let result = if a.cancel.load(Ordering::Relaxed) {
                Err("Stopped".into())
            } else {
                result
            };
            match result {
                Ok(text) if !text.trim().is_empty() => {
                    a.pending.replace(Some(Field::manual(
                        "Launch output",
                        &text,
                        if run {
                            "Selected process · stdout and stderr"
                        } else {
                            "Selected UTF-8 text file"
                        },
                    )));
                    a.show_page(2);
                }
                other => {
                    a.show_page(2);
                    if a.cancel.load(Ordering::Relaxed) {
                        a.message("Stopped. New output discarded.");
                    } else {
                        a.error(
                            &other
                                .err()
                                .unwrap_or_else(|| "This file contains no text.".into()),
                        );
                    }
                }
            }
            glib::ControlFlow::Break
        });
    }

    fn review(self: &Rc<Self>) {
        let options = card(&self.body, 9);
        let header = row(10);
        fill(&header, &label("Hide personal information", "heading"));
        let reset = button("view-refresh", "Reset filters", "flat");
        add(&header, &reset);
        add(&options, &header);
        self.click(&reset, |a| {
            a.masks.set(privacy::DEFAULT);
            a.show_page(3);
        });
        add(&options,&wrap("Uncheck to reveal a category in both formats. Hardware, IDs and timestamps can identify you. Review all fields for details the filters missed.","fine"));
        let masks = FlowBox::new();
        masks.set_min_children_per_line(1);
        masks.set_max_children_per_line(5);
        masks.set_column_spacing(6);
        masks.set_selection_mode(SelectionMode::None);
        for (i, name) in privacy::MASKS.iter().enumerate() {
            let chk = CheckButton::with_label(name);
            chk.set_active(self.masks.get()[i]);
            masks.insert(&chk, -1);
            let a = self.clone();
            chk.connect_toggled(move |b| {
                let mut m = a.masks.get();
                m[i] = b.is_active();
                a.masks.set(m);
                a.show_page(3);
            });
        }
        add(&options, &masks);
        let tools = row(8);
        add(&self.body, &tools);
        for (f, name) in [(Format::Markdown, "Markdown"), (Format::Json, "JSON")] {
            let b = button(
                "",
                name,
                if self.format.get() == f {
                    "primary"
                } else {
                    ""
                },
            );
            add(&tools, &b);
            self.click(&b, move |a| {
                a.format.set(f);
                a.show_page(3);
            });
        }
        fill(&tools, &col(0));
        let edit = button("document-edit", "Edit fields", "");
        add(&tools, &edit);
        self.click(&edit, |a| a.edit());
        let view = editor(&self.body, &self.render(), false, 125, true);
        if let Some(o) = view.accessible() {
            o.set_name("Complete report preview");
        }
        let foot = row(10);
        add(&self.body, &foot);
        if self.pending.borrow().is_some() {
            fill(&foot, &wrap("Unconfirmed output is excluded.", "fine"));
        } else {
            fill(
                &foot,
                &wrap("Only the previewed format will be saved.", "fine"),
            );
        }
        let clip = button("edit-copy", "Copy report", "");
        add(&foot, &clip);
        self.click(&clip, |a| {
            copy(&a.render());
            a.message("Report copied. Your clipboard manager may retain it.");
        });
        let save = button("document-save-as", "Export report", "primary");
        add(&foot, &save);
        self.click(&save, |a| a.export_file());
    }
    fn render(&self) -> String {
        self.report
            .borrow()
            .render(self.format.get(), &self.privacy, self.masks.get())
    }
    fn edit(self: &Rc<Self>) {
        let d = Dialog::with_buttons(
            Some("Edit a report field"),
            Some(&self.win),
            DialogFlags::MODAL,
            &[
                ("Cancel", ResponseType::Cancel),
                ("Apply edit", ResponseType::Accept),
            ],
        );
        d.set_default_size(550, 370);
        let body = d.content_area();
        pad(&body, 18, 14);
        body.set_spacing(12);
        let select = ComboBoxText::new();
        add(&body, &select);
        let r = self
            .report
            .borrow()
            .sanitized(&self.privacy, self.masks.get());
        let fields = r.fields().cloned().collect::<Vec<_>>();
        for f in &fields {
            select.append_text(f.name);
        }
        add(&body,&wrap("Edit one field at a time. Applying replaces its original text with the visible value. An empty field is marked skipped.",""));
        let edit = editor(&body, "", true, 140, true);
        let buf = edit.buffer().unwrap();
        let source = buf.clone();
        select.connect_changed(move |s| {
            if let Some(i) = s.active() {
                let f = &fields[i as usize];
                source.set_text(if f.status == Status::Skipped {
                    ""
                } else {
                    &f.value
                });
            }
        });
        select.set_active(Some(4));
        d.show_all();
        if d.run() == ResponseType::Accept {
            let i = select.active().unwrap_or(4) as usize;
            let value = contents(&buf);
            if value.len() > process::LIMIT {
                d.close();
                self.error("Use at most 128 KiB per field.");
                return;
            }
            if i < 4 && (value.chars().count() > 256 || value.contains('\n')) {
                d.close();
                self.error("Use a single line of up to 256 characters for game details.");
                return;
            }
            if i == 4 && value.len() > 16384 {
                d.close();
                self.error("Use at most 16 KiB for the issue description.");
                return;
            }
            let mut r = self.report.borrow_mut();
            if let Some(f) = r.fields_mut().nth(i) {
                let prior = f.status;
                *f = Field::manual(f.name, &privacy::scrub(&value), f.method);
                if prior == Status::Failed && !value.trim().is_empty() {
                    f.status = Status::Failed;
                }
                f.edited = true;
            };
        }
        d.close();
        self.show_page(3);
    }
    fn export_file(self: &Rc<Self>) {
        let filename = if self.format.get() == Format::Json {
            "game-report.json"
        } else {
            "game-report.md"
        };
        if let Some(p) = choose(
            &self.win,
            FileChooserAction::Save,
            "Save report to a new file",
            filename,
        ) {
            let text = self.render();
            self.busy(true);
            self.body.set_sensitive(false);
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(report::save_new(&p, &text));
            });
            let a = self.clone();
            glib::timeout_add_local(Duration::from_millis(50), move || {
                let result = match rx.try_recv() {
                    Ok(r) => r,
                    Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(_) => Err(std::io::Error::other("Save interrupted")),
                };
                a.busy(false);
                a.body.set_sensitive(true);
                match result{
                    Ok(())=>a.message("Report saved to the selected location."),
                    Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>a.error("That file already exists. Choose a new filename to keep the original."),
                    Err(e)=>a.error(&format!("Save failed ({e}). Check permissions and available space. A partial file may remain.")),
                }
                glib::ControlFlow::Break
            });
        }
    }
}
