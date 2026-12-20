//! Predecoded pixels keep setup independent of distro-specific image loaders.
use gtk::{
    gdk_pixbuf::{Colorspace, Pixbuf},
    glib::Bytes,
};

pub fn icon() -> Pixbuf {
    const RGBA: &[u8; 96 * 96 * 4] = include_bytes!("../packaging/icons/96.rgba");
    Pixbuf::from_bytes(
        &Bytes::from_static(RGBA),
        Colorspace::Rgb,
        true,
        8,
        96,
        96,
        96 * 4,
    )
}
