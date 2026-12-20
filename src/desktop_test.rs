//! Run on a private display. These tests interact with real GTK controls and clipboard.
use super::*;
use std::{fs, os::unix::fs::PermissionsExt, path::Path, time::Instant};
use tempfile::tempdir;

fn walk(root: &Widget) -> Vec<Widget> {
    let mut v = vec![root.clone()];
    if let Some(c) = root.downcast_ref::<Container>() {
        for w in c.children() {
            v.extend(walk(&w));
        }
    }
    v
}

fn named<T: IsA<Widget> + glib::types::StaticType>(root: &impl IsA<Widget>, name: &str) -> T {
    walk(root.as_ref())
        .into_iter()
        .filter_map(|w| w.downcast::<T>().ok())
        .find(|w| w.accessible().and_then(|a| a.name()).as_deref() == Some(name))
        .unwrap_or_else(|| panic!("Could not find {name}"))
}

fn pump(a: &App) {
    let start = Instant::now();
    loop {
        while gtk::events_pending() {
            gtk::main_iteration_do(false);
        }
        if !a.busy.get() {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(12));
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn respond(action: impl FnOnce(&Dialog) + 'static) {
    glib::timeout_add_local_once(Duration::from_millis(120), move || {
        let dialog = Window::list_toplevels()
            .into_iter()
            .filter(|w| w.is_visible())
            .find_map(|w| w.downcast::<Dialog>().ok())
            .expect("visible modal dialog");
        eprintln!("Dialog {:?}", dialog.title());
        action(&dialog);
    });
}
fn accept() {
    respond(|d| d.response(ResponseType::Accept));
}
fn pick(path: &Path, launch: bool) {
    let path = path.to_path_buf();
    respond(move |d| {
        let file = d.downcast_ref::<FileChooserDialog>().unwrap().clone();
        if file.action() == FileChooserAction::Save {
            file.set_current_folder(path.parent().unwrap());
            file.set_current_name(path.file_name().unwrap().to_str().unwrap());
        } else {
            file.set_filename(&path);
        }
        glib::timeout_add_local_once(Duration::from_millis(350), move || {
            if launch {
                glib::timeout_add_local_once(Duration::from_millis(250), || {
                    if let Some(d) = Window::list_toplevels()
                        .into_iter()
                        .filter(|w| w.is_visible())
                        .find_map(|w| w.downcast::<MessageDialog>().ok())
                    {
                        eprintln!("Confirm launch");
                        d.response(ResponseType::Accept);
                    }
                });
            }
            eprintln!("Chosen {:?}", file.filename());
            file.response(ResponseType::Accept);
        });
    });
}
#[test]
#[ignore = "uses display and clipboard, run under Xvfb"]
fn desktop_workflow() {
    gtk::init().unwrap();
    let dir = tempdir().unwrap();
    let a = App::new();
    a.win.show_all();
    a.show_page(0);
    let click = |s: &str| {
        eprintln!("Click {s}");
        let b = named::<Button>(&a.body, s);
        assert!(b.is_sensitive());
        b.emit_clicked();
        pump(&a);
    };
    click("Collect system info");
    assert!(a
        .report
        .borrow()
        .system
        .iter()
        .all(|f| f.value != "Not collected"));
    a.nav[1].emit_clicked();
    named::<Entry>(&a.body, GAME[0]).set_text("A sample game");
    named::<TextView>(&a.body, GAME[4])
        .buffer()
        .unwrap()
        .set_text("Fails to launch");
    pick(dir.path(), false);
    click("Choose folder");
    assert_eq!(a.report.borrow().system[14].status, Status::Succeeded);
    a.nav[2].emit_clicked();
    let path = dir.path().join("selected.log");
    fs::write(
        &path,
        "loading /home/amy/file\nGPU reset 192.0.2.9\npassword: HiddenValue",
    )
    .unwrap();
    pick(&path, false);
    click("Select log file");
    assert!(a.pending.borrow().is_some());
    assert!(!a.render().contains("GPU reset"));
    click("Include output");
    assert!(a.render().contains("GPU reset [ip]"));
    assert!(!a.render().contains("HiddenValue"));
    assert!(!a.render().contains("amy"));
    let fixture = dir.path().join("succeed");
    fs::copy("/usr/bin/true", &fixture).unwrap();
    pick(&fixture, true);
    click("Capture launch output");
    assert!(a
        .pending
        .borrow()
        .as_ref()
        .unwrap()
        .value
        .contains("Exit status: 0"));
    click("Discard");
    let sleeper = dir.path().join("sleeper");
    fs::write(&sleeper, "#!/bin/sh\nexec /usr/bin/sleep 8\n").unwrap();
    fs::set_permissions(&sleeper, fs::Permissions::from_mode(0o700)).unwrap();
    a.read_source(sleeper, true);
    std::thread::sleep(Duration::from_millis(100));
    click("Stop");
    assert!(a.pending.borrow().is_none());
    a.export.emit_clicked();
    assert_eq!(a.page.get(), 3);
    named::<CheckButton>(&a.body, "IP addresses").set_active(false);
    assert!(a.render().contains("192.0.2.9"));
    click("Reset filters");
    respond(|d| {
        let t = walk(d.as_ref())
            .into_iter()
            .find_map(|w| w.downcast::<TextView>().ok())
            .unwrap();
        t.buffer().unwrap().set_text("Edited issue");
        d.response(ResponseType::Accept);
    });
    click("Edit fields");
    for (format, filename) in [("Markdown", "sample.md"), ("JSON", "sample.json")] {
        click(format);
        let shown = contents(
            &named::<TextView>(&a.body, "Complete report preview")
                .buffer()
                .unwrap(),
        );
        assert!(
            shown.contains("Edited issue")
                && shown.contains("A sample game")
                && shown.contains("GPU reset")
        );
        assert!(!shown.contains("192.0.2.9"));
        click("Copy report");
        assert_eq!(
            Clipboard::get(&gdk::SELECTION_CLIPBOARD)
                .wait_for_text()
                .unwrap()
                .as_str(),
            shown
        );
        let path = dir.path().join(filename);
        pick(&path, false);
        click("Export report");
        assert_eq!(fs::read_to_string(path).unwrap(), shown);
    }
    accept();
    named::<Button>(&a.side, "Load demo data").emit_clicked();
    assert!(a.report.borrow().demo);
    click("Copy errors");
    accept();
    named::<Button>(&a.side, "Clear collected data").emit_clicked();
    assert!(!a.report.borrow().demo);
    assert!(a
        .report
        .borrow()
        .fields()
        .all(|f| f.status == Status::Skipped));
    assert!(a.folder.borrow().is_none());
    a.win.hide();
}
