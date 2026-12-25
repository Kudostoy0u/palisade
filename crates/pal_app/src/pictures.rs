//! Fetches the pictures of the loading screen: finds the files, reads them on a thread of their own, uploads them.
//! Which picture comes when is decided by the interface, see `pal_ui/src/loading.rs`.
//!
//! A picture is `<name>.jpg`. If `<name>_figures.jpg` and `<name>_matte.jpg` lie beside it, all of the same size, the
//! figures become a second layer: the matte is white where a figure is.
use crate::{gfx::Renderer, paths::Paths};
use pal_core::{scene::UiTex, Image};
use pal_ui::Ui;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// Larger pictures than this many pixels per side are refused.
#[cfg(target_os = "macos")]
const MAX_SIDE: usize = 8192;

/// A decoded picture. With figures the image is twice as high as `size` says: place above, figures below.
struct Decoded {
    image: Image,
    size: (u32, u32),
    figures: bool,
}

pub struct Pictures {
    folder: Option<PathBuf>,
    /// one number: how many loading screens there have been. It chooses the first picture.
    counter: PathBuf,
    /// scripts and headless runs: always the same first picture, and frames wait for it
    automated: bool,
    active: bool,
    reading: Option<(usize, Receiver<Option<Decoded>>)>,
}

impl Pictures {
    pub fn new(paths: &Paths, automated: bool) -> Pictures {
        let shipped = crate::assets::shipped().map(|content| content.join("loading"));
        let folder = [shipped, Some(paths.cache.join("loading"))].into_iter().flatten().find(|f| f.is_dir());
        let counter = paths.support.join("loading_screens");
        Pictures { folder, counter, automated, active: false, reading: None }
    }

    /// Call once a frame. `loading` says whether the loading screen is up; the textures live only as long as it is.
    pub fn serve(&mut self, ui: &mut Ui, r: &mut Renderer, loading: bool) {
        if loading && !self.active {
            let mut files = self.files();
            let selected = ["", "pier_run", "rescue", "aurora"][ui.media[1] as usize];
            if files.iter().any(|f| f == selected) { files.retain(|f| f == selected); }
            ui.set_pictures(files, self.count());
        }
        if !loading && self.active {
            self.reading = None;
            for tex in [UiTex::PictureA, UiTex::PictureB] {
                let _ = r.set_ui_picture(tex, None);
            }
        }
        self.active = loading;
        if !loading {
            return;
        }
        if self.reading.is_none() {
            if let (Some(folder), Some((slot, name))) = (&self.folder, ui.wanted_picture()) {
                self.reading = Some((slot, read_later(folder.clone(), name)));
            }
        }
        let Some((slot, from)) = &self.reading else { return };
        let slot = *slot;
        let answer = if self.automated { from.recv().map_err(|_| TryRecvError::Disconnected) } else { from.try_recv() };
        let decoded = match answer {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
            Ok(decoded) => decoded,
        };
        self.reading = None;
        let tex = if slot == 0 { UiTex::PictureA } else { UiTex::PictureB };
        match decoded.filter(|d| r.set_ui_picture(tex, Some(&d.image)).is_ok()) {
            Some(d) => ui.picture_ready(slot, d.size, d.figures),
            None => ui.picture_failed(slot),
        }
    }

    /// Names of the pictures without ending, sorted, without their layers.
    fn files(&self) -> Vec<String> {
        let entries = self.folder.iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten();
        let names = entries.filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".jpg")?.to_string()));
        let mut files: Vec<String> = names.filter(|n| !n.ends_with("_figures") && !n.ends_with("_matte")).collect();
        files.sort();
        files
    }

    fn count(&self) -> u32 {
        if self.automated {
            return 0;
        }
        let before = std::fs::read_to_string(&self.counter).ok().and_then(|t| t.trim().parse::<u32>().ok());
        let now = before.map_or_else(first_start, |n| n.wrapping_add(1));
        if let Err(e) = crate::paths::write_atomic(&self.counter, now.to_string().as_bytes()) {
            crate::warn!("loading", "cannot remember the last picture: {e}");
        }
        now
    }
}

/// Another picture first for every player.
fn first_start() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_micros())
}

fn read_later(folder: PathBuf, name: String) -> Receiver<Option<Decoded>> {
    let (send, receive) = channel();
    let job = move || {
        let decoded = read(&folder, &name);
        if decoded.is_none() {
            crate::warn!("loading", "cannot read the picture {name}");
        }
        let _ = send.send(decoded);
    };
    // without a thread the sender is dropped, and the picture counts as unreadable
    let _ = std::thread::Builder::new().name("loading-pictures".into()).spawn(job);
    receive
}

fn read(folder: &Path, name: &str) -> Option<Decoded> {
    let mut image = decode(&folder.join(format!("{name}.jpg")))?;
    let size = (image.w, image.h);
    let layer = |kind: &str| Some(folder.join(format!("{name}_{kind}.jpg"))).filter(|p| p.is_file()).and_then(|p| decode(&p));
    let same = |i: &Image| (i.w, i.h) == size;
    let layers = layer("figures").filter(same).zip(layer("matte").filter(same));
    let figures = layers.is_some();
    if let Some((shape, matte)) = layers {
        image.px.extend(shape.px.iter().zip(&matte.px).map(|(c, m)| [c[0], c[1], c[2], m[0]]));
        image.h *= 2;
    }
    Some(Decoded { image, size, figures })
}

#[cfg(not(target_os = "macos"))]
fn decode(_: &Path) -> Option<Image> {
    None
}

/// Lets macOS read the file (ImageIO), as sRGB bytes.
#[cfg(target_os = "macos")]
fn decode(path: &Path) -> Option<Image> {
    use mac::*;
    let bytes = std::fs::read(path).ok()?;
    // SAFETY: every object is checked before use and released exactly once by `Owned`; the context draws into `px`,
    // which has w * h * 4 bytes and outlives it.
    unsafe {
        let data = Owned::new(CFDataCreate(NONE, bytes.as_ptr(), bytes.len() as isize))?;
        let source = Owned::new(CGImageSourceCreateWithData(data.0, NONE))?;
        let picture = Owned::new(CGImageSourceCreateImageAtIndex(source.0, 0, NONE))?;
        let (w, h) = (CGImageGetWidth(picture.0), CGImageGetHeight(picture.0));
        if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
            return None;
        }
        let space = Owned::new(CGColorSpaceCreateWithName(kCGColorSpaceSRGB))?;
        let mut px = vec![[255u8; 4]; w * h];
        let to = px.as_mut_ptr().cast();
        let context = Owned::new(CGBitmapContextCreate(to, w, h, 8, w * 4, space.0, ALPHA_NONE_SKIP_LAST))?;
        CGContextDrawImage(context.0, Rect { x: 0.0, y: 0.0, w: w as f64, h: h as f64 }, picture.0);
        drop(context);
        Some(Image { w: w as u32, h: h as u32, px })
    }
}

/// The few system calls behind [`decode`].
#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;
    pub type Ref = *const c_void;
    pub const NONE: Ref = std::ptr::null();
    /// red, green, blue, one unused byte
    pub const ALPHA_NONE_SKIP_LAST: u32 = 5;
    #[repr(C)]
    pub struct Rect {
        pub x: f64,
        pub y: f64,
        pub w: f64,
        pub h: f64,
    }
    /// A Core Foundation object that we have to release.
    pub struct Owned(pub Ref);
    impl Owned {
        pub fn new(r: Ref) -> Option<Owned> {
            // `then_some` would build the object even for null, and release it again
            (!r.is_null()).then(|| Owned(r))
        }
    }
    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: not null, and nobody else releases it
            unsafe { CFRelease(self.0) }
        }
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        pub fn CFDataCreate(allocator: Ref, bytes: *const u8, length: isize) -> Ref;
        pub fn CFRelease(object: Ref);
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        pub static kCGColorSpaceSRGB: Ref;
        pub fn CGColorSpaceCreateWithName(name: Ref) -> Ref;
        pub fn CGImageGetWidth(image: Ref) -> usize;
        pub fn CGImageGetHeight(image: Ref) -> usize;
        pub fn CGBitmapContextCreate(to: *mut c_void, w: usize, h: usize, bits: usize, row: usize, space: Ref, info: u32) -> Ref;
        pub fn CGContextDrawImage(context: Ref, rect: Rect, image: Ref);
    }
    #[link(name = "ImageIO", kind = "framework")]
    extern "C" {
        pub fn CGImageSourceCreateWithData(data: Ref, options: Ref) -> Ref;
        pub fn CGImageSourceCreateImageAtIndex(source: Ref, index: usize, options: Ref) -> Ref;
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// macOS looks at the content of a file, not at its ending, so the tests can write PNG.
    fn write(folder: &Path, name: &str, px: Vec<[u8; 4]>) {
        let image = Image { w: 2, h: px.len() as u32 / 2, px };
        image.save_png(folder.join(format!("{name}.jpg"))).unwrap();
    }

    fn close(a: [u8; 4], b: [u8; 4]) -> bool {
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3)
    }

    #[test]
    fn reads_pictures_the_right_way_up_and_joins_the_layers() {
        let folder = std::env::temp_dir().join(format!("palisade_pictures_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (red, green, blue, grey) = ([200, 20, 20, 255], [20, 200, 20, 255], [20, 20, 200, 255], [90, 90, 90, 255]);
        write(&folder, "plain", vec![red, green, blue, grey]);
        write(&folder, "deep", vec![grey; 4]);
        write(&folder, "deep_figures", vec![red; 4]);
        write(&folder, "deep_matte", vec![[255; 4], [0, 0, 0, 255], [255; 4], [255; 4]]);
        std::fs::write(folder.join("broken.jpg"), b"no picture").unwrap();

        let plain = read(&folder, "plain").unwrap();
        assert!(!plain.figures && plain.size == (2, 2));
        assert!([red, green, blue, grey].iter().zip(&plain.image.px).all(|(a, b)| close(*a, *b)), "{:?}", plain.image.px);

        let deep = read(&folder, "deep").unwrap();
        assert!(deep.figures && deep.size == (2, 2) && deep.image.h == 4 && deep.image.px.len() == 8);
        let alpha: Vec<u8> = deep.image.px[4..].iter().map(|p| p[3]).collect();
        assert_eq!(alpha, [255, 0, 255, 255]);
        assert!(read(&folder, "broken").is_none() && read(&folder, "missing").is_none());

        let counter = folder.join("loading_screens");
        let pictures = Pictures { folder: Some(folder.clone()), counter, automated: false, active: false, reading: None };
        assert_eq!(pictures.files(), ["broken", "deep", "plain"]);
        assert_eq!(pictures.count().wrapping_add(1), pictures.count(), "every loading screen starts one further");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
