use gtk::{prelude::*, Align, Box as B, Orientation::*, *};
pub fn row(space: i32) -> B {
    B::new(Horizontal, space)
}
pub fn col(space: i32) -> B {
    B::new(Vertical, space)
}
pub fn add(b: &B, w: &impl IsA<Widget>) {
    b.pack_start(w, false, false, 0);
}
pub fn fill(b: &B, w: &impl IsA<Widget>) {
    b.pack_start(w, true, true, 0);
}
pub fn class(w: &impl IsA<Widget>, c: &str) {
    for name in c.split_whitespace() {
        w.style_context().add_class(name);
    }
}
pub fn pad(w: &impl IsA<Widget>, x: i32, y: i32) {
    w.set_margin_start(x);
    w.set_margin_end(x);
    w.set_margin_top(y);
    w.set_margin_bottom(y);
}
pub fn label(s: &str, c: &str) -> Label {
    let l = Label::new(Some(s));
    class(&l, c);
    l.set_xalign(0.);
    l
}
pub fn wrap(s: &str, c: &str) -> Label {
    let l = label(s, c);
    l.set_line_wrap(true);
    l.set_line_wrap_mode(pango::WrapMode::WordChar);
    l.set_max_width_chars(30);
    l
}
pub fn badge(s: &str, c: &str) -> Label {
    let l = label(s, "badge");
    class(&l, c);
    l.set_valign(Align::Center);
    l
}
// Draw controls with Cairo. Missing GdkPixbuf plugins must not prevent startup.
pub fn icon(name: &str) -> DrawingArea {
    let w = DrawingArea::new();
    w.set_size_request(18, 18);
    w.set_widget_name(name);
    class(&w, "glyph");
    w.connect_draw(|w, cr| {
        let style = w.style_context();
        let color = style.color(w.state_flags());
        let (width, height) = (w.allocated_width() as f64, w.allocated_height() as f64);
        if style.has_class("tile") {
            gtk::render_background(&style, cr, 0., 0., width, height);
        }
        cr.translate(width / 2. - 9., height / 2. - 9.);
        cr.set_source_rgba(color.red(), color.green(), color.blue(), color.alpha());
        cr.set_line_width(1.55);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_line_join(cairo::LineJoin::Round);
        let path = |points: &[(u8, u8)]| {
            cr.move_to(points[0].0 as f64, points[0].1 as f64);
            for &(x, y) in &points[1..] {
                cr.line_to(x as f64, y as f64);
            }
        };
        match w.widget_name().as_str() {
            "computer" | "video-display" => {
                cr.rectangle(1.5, 2.5, 15., 10.);
                path(&[(9, 13), (9, 16)]);
                path(&[(5, 16), (13, 16)]);
            }
            "preferences-system" => {
                cr.rectangle(4., 4., 10., 10.);
                cr.rectangle(7., 7., 4., 4.);
                for i in [6, 9, 12] {
                    for (s, e) in [(2, 4), (14, 16)] {
                        path(&[(i, s), (i, e)]);
                        path(&[(s, i), (e, i)]);
                    }
                }
            }
            "applications-games" => {
                path(&[
                    (2, 14),
                    (1, 13),
                    (3, 5),
                    (5, 4),
                    (13, 4),
                    (15, 5),
                    (17, 13),
                    (16, 14),
                    (14, 14),
                    (12, 11),
                    (6, 11),
                    (4, 14),
                    (2, 14),
                ]);
                path(&[(4, 8), (8, 8)]);
                path(&[(6, 6), (6, 10)]);
                path(&[(12, 9), (12, 9)]);
                path(&[(14, 7), (14, 7)]);
            }
            "drive-harddisk" => {
                path(&[(2, 10), (4, 4), (14, 4), (16, 10)]);
                cr.rectangle(2., 10., 14., 5.);
                path(&[(12, 12), (13, 12)]);
            }
            "utilities-terminal" => {
                cr.rectangle(1.5, 2.5, 15., 13.);
                path(&[(5, 6), (8, 9), (5, 12)]);
                path(&[(10, 12), (13, 12)]);
            }
            "view-refresh" => {
                cr.arc(9., 9., 6.5, -0.5, 4.9);
                path(&[(8, 1), (11, 3), (8, 5)]);
            }
            "security-high" => {
                path(&[(2, 4), (9, 1), (16, 4), (15, 11), (9, 17), (3, 11), (2, 4)]);
                path(&[(6, 9), (8, 11), (12, 7)]);
            }
            "view-grid" => {
                for x in [2., 11.] {
                    for y in [2., 11.] {
                        cr.rectangle(x, y, 5., 5.);
                    }
                }
            }
            "user-trash" => {
                path(&[(4, 5), (5, 16), (13, 16), (14, 5)]);
                path(&[(2, 4), (16, 4)]);
                path(&[(7, 2), (11, 2)]);
                for x in [8, 10] {
                    path(&[(x, 7), (x, 13)]);
                }
            }
            "document-save-as" => {
                path(&[(2, 11), (2, 15), (16, 15), (16, 11)]);
                path(&[(9, 2), (9, 11)]);
                path(&[(5, 7), (9, 11), (13, 7)]);
            }
            "edit-copy" => {
                cr.rectangle(6., 5., 10., 11.);
                path(&[(12, 3), (12, 2), (2, 2), (2, 12), (4, 12)]);
            }
            "document-print-preview" => {
                cr.rectangle(3., 2., 12., 14.);
                path(&[(6, 6), (12, 6)]);
                path(&[(6, 9), (12, 9)]);
                path(&[(6, 12), (9, 12)]);
            }
            "go-next" | "pan-end" => path(&[(7, 4), (12, 9), (7, 14)]),
            "pan-down" => path(&[(4, 7), (9, 12), (14, 7)]),
            "list-add" => {
                path(&[(3, 9), (15, 9)]);
                path(&[(9, 3), (9, 15)]);
            }
            "media-playback-start" => path(&[(4, 2), (15, 9), (4, 16), (4, 2)]),
            "media-playback-stop" => cr.rectangle(4., 4., 10., 10.),
            "document-edit" => path(&[(2, 16), (3, 12), (13, 2), (16, 5), (6, 15), (2, 16)]),
            "edit-clear" => {
                path(&[(4, 4), (14, 14)]);
                path(&[(4, 14), (14, 4)]);
            }
            _ => path(&[(2, 15), (2, 3), (7, 3), (9, 5), (16, 5), (16, 15), (2, 15)]),
        }
        let _ = cr.stroke();
        glib::Propagation::Proceed
    });
    w
}
pub fn button(name: &str, text: &str, c: &str) -> Button {
    let b = Button::new();
    let content = row(10);
    if !name.is_empty() {
        add(&content, &icon(name));
    }
    add(&content, &label(text, ""));
    if !c.contains("nav") {
        content.set_halign(Align::Center);
    }
    b.add(&content);
    class(&b, c);
    if let Some(a) = b.accessible() {
        a.set_name(text);
    }
    b.set_valign(Align::Center);
    b
}
pub fn line(b: &B) {
    let l = col(0);
    class(&l, "rule");
    add(b, &l);
}
pub fn scroll(w: &impl IsA<Widget>, min: i32) -> ScrolledWindow {
    let s = ScrolledWindow::new(Adjustment::NONE, Adjustment::NONE);
    s.set_policy(PolicyType::Never, PolicyType::Automatic);
    s.set_min_content_height(min);
    s.add(w);
    s
}
pub fn editor(b: &B, value: &str, editable: bool, height: i32, expand: bool) -> TextView {
    let t = TextView::new();
    t.set_wrap_mode(WrapMode::WordChar);
    t.set_editable(editable);
    t.set_cursor_visible(editable);
    t.set_monospace(!editable);
    t.set_accepts_tab(false);
    t.set_pixels_above_lines(2);
    t.set_pixels_below_lines(2);
    t.buffer().unwrap().set_text(value);
    let s = scroll(&t, height);
    class(&s, "editor");
    if expand {
        fill(b, &s);
    } else {
        add(b, &s);
    }
    t
}
pub fn contents(buf: &TextBuffer) -> String {
    let (a, b) = buf.bounds();
    buf.text(&a, &b, false).unwrap_or_default().to_string()
}
pub fn copy(s: &str) {
    Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(s);
}

pub fn card(parent: &B, space: i32) -> B {
    let border = col(0);
    class(&border, "card");
    let body = col(space);
    pad(&body, 20, 18);
    add(&border, &body);
    add(parent, &border);
    body
}

pub fn ask(w: &Window, title: &str, msg: &str, ok: &str) -> bool {
    let d = MessageDialog::new(
        Some(w),
        DialogFlags::MODAL,
        MessageType::Question,
        ButtonsType::None,
        title,
    );
    d.set_secondary_text(Some(msg));
    d.add_buttons(&[("Cancel", ResponseType::Cancel), (ok, ResponseType::Accept)]);
    d.set_default_response(ResponseType::Cancel);
    let response = d.run();
    d.hide();
    d.close();
    response == ResponseType::Accept
}

pub fn choose(
    w: &Window,
    mode: FileChooserAction,
    title: &str,
    filename: &str,
) -> Option<std::path::PathBuf> {
    let d = FileChooserDialog::with_buttons(
        Some(title),
        Some(w),
        mode,
        &[
            ("Cancel", ResponseType::Cancel),
            (
                if mode == FileChooserAction::Save {
                    "Save"
                } else {
                    "Select"
                },
                ResponseType::Accept,
            ),
        ],
    );
    d.set_local_only(true);
    d.set_default_response(ResponseType::Accept);
    if !filename.is_empty() {
        d.set_current_name(filename);
    }
    let path = if d.run() == ResponseType::Accept {
        d.filename()
    } else {
        None
    };
    d.hide();
    d.close();
    path
}

pub fn artwork(brand: bool) -> DrawingArea {
    let canvas = DrawingArea::new();
    if brand {
        canvas.set_size_request(42, 46);
    } else {
        canvas.set_size_request(198, 140);
    }
    canvas.connect_draw(move |a, cr| {
        let poly = |points: &[(f64, f64)], color: (f64, f64, f64), fill: bool| {
            cr.set_source_rgb(color.0, color.1, color.2);
            cr.move_to(points[0].0, points[0].1);
            for (x, y) in &points[1..] {
                cr.line_to(*x, *y);
            }
            if fill {
                cr.close_path();
                let _ = cr.fill();
            } else {
                let _ = cr.stroke();
            }
        };
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_line_join(cairo::LineJoin::Round);
        let mint = (0.46, 0.94, 0.82);
        if brand {
            cr.translate(0., (a.allocated_height() - 46) as f64 / 2.);
            poly(
                &[
                    (21., 2.),
                    (40., 9.),
                    (38., 28.),
                    (32., 37.),
                    (21., 44.),
                    (10., 37.),
                    (4., 28.),
                    (2., 9.),
                ],
                mint,
                true,
            );
            let ink = (0.06, 0.15, 0.27);
            cr.set_line_width(3.4);
            poly(
                &[
                    (10., 17.),
                    (16., 17.),
                    (20., 26.),
                    (25., 13.),
                    (29., 21.),
                    (33., 21.),
                ],
                ink,
                false,
            );
        } else {
            cr.translate(98., a.allocated_height() as f64 / 2.);
            cr.set_line_width(1.5);
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    poly(
                        &[(i * 46., j * 19.), (i * 76., j * 34.), (i * 76., j * 48.)],
                        (0.38, 0.57, 0.91),
                        false,
                    );
                    cr.arc(i * 76., j * 48., 3., 0., std::f64::consts::TAU);
                    cr.set_source_rgb(0.52, 0.84, 1.);
                    let _ = cr.fill();
                    poly(
                        &[(i * 61., j * 9.), (i * 88., j * 22.)],
                        (0.38, 0.57, 0.91),
                        false,
                    );
                }
            }
            for (y, top, left, right) in [
                (
                    18.,
                    (0.31, 0.5, 0.91),
                    (0.2, 0.35, 0.76),
                    (0.12, 0.24, 0.59),
                ),
                (-2., (0.5, 0.68, 1.), (0.31, 0.48, 0.91), (0.22, 0.35, 0.75)),
                (-22., mint, (0.19, 0.77, 0.7), (0.08, 0.58, 0.58)),
            ] {
                poly(
                    &[(-63., y), (0., y + 33.), (0., y + 44.), (-63., y + 11.)],
                    left,
                    true,
                );
                poly(
                    &[(63., y), (0., y + 33.), (0., y + 44.), (63., y + 11.)],
                    right,
                    true,
                );
                poly(
                    &[(-63., y), (0., y - 33.), (63., y), (0., y + 33.)],
                    top,
                    true,
                );
                for i in [0., 1., 2.] {
                    cr.arc(
                        41. + 6. * i,
                        y + 17. - 3.1 * i,
                        1.6,
                        0.,
                        std::f64::consts::TAU,
                    );
                    cr.set_source_rgb(0.8, 1., 1.);
                    let _ = cr.fill();
                }
            }
            cr.set_line_width(6.);
            poly(
                &[(-21., -21.), (-6., -12.), (21., -30.)],
                (0.05, 0.29, 0.38),
                false,
            );
        }
        glib::Propagation::Proceed
    });
    canvas
}
