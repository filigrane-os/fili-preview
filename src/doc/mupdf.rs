// Rust side of the MuPDF shim (src/doc/mupdf_shim.c): the raw declarations, and `Mu`, which owns one MuPDF context and the
// documents opened in it. A context belongs to one thread: `Mu` lives on the worker of src/doc/engine.rs and never leaves it.
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_float, c_int, c_void};

#[repr(C)]
struct FzContext(c_void);
#[repr(C)]
struct FzDocument(c_void);

#[repr(C)]
#[derive(Clone, Copy)]
struct RawChar {
    c: c_int,
    line: c_int,
    x0: c_float,
    y0: c_float,
    x1: c_float,
    y1: c_float,
}

#[repr(C)]
struct RawOutline {
    level: c_int,
    page: c_int,
    y: c_float,
    title: *mut c_char,
    uri: *mut c_char,
}

#[repr(C)]
struct RawLink {
    x0: c_float,
    y0: c_float,
    x1: c_float,
    y1: c_float,
    page: c_int,
    y: c_float,
    uri: *mut c_char,
}

#[repr(C)]
struct RawAnnot {
    kind: c_int,
    x0: c_float,
    y0: c_float,
    x1: c_float,
    y1: c_float,
    contents: *mut c_char,
    font: [c_char; 32],
    size: c_float,
    rgb: [c_float; 3],
    align: c_int,
}

#[repr(C)]
struct RawWidget {
    kind: c_int,
    x0: c_float,
    y0: c_float,
    x1: c_float,
    y1: c_float,
    name: *mut c_char,
    value: *mut c_char,
    options: *mut c_char,
}

unsafe extern "C" {
    fn ep_last_error() -> *const c_char;
    fn ep_free(p: *mut c_void);
    fn ep_version() -> *const c_char;
    fn ep_new_context() -> *mut FzContext;
    fn ep_drop_context(ctx: *mut FzContext);
    fn ep_open(ctx: *mut FzContext, path: *const c_char, w: c_float, h: c_float, em: c_float) -> *mut FzDocument;
    fn ep_new_pdf(ctx: *mut FzContext) -> *mut FzDocument;
    fn ep_open_html(
        ctx: *mut FzContext,
        html: *const c_char,
        len: usize,
        dir: *const c_char,
        w: c_float,
        h: c_float,
        em: c_float,
    ) -> *mut FzDocument;
    fn ep_drop_doc(ctx: *mut FzContext, doc: *mut FzDocument);
    fn ep_relayout(ctx: *mut FzContext, doc: *mut FzDocument, w: c_float, h: c_float, em: c_float) -> c_int;
    fn ep_needs_password(ctx: *mut FzContext, doc: *mut FzDocument) -> c_int;
    fn ep_authenticate(ctx: *mut FzContext, doc: *mut FzDocument, password: *const c_char) -> c_int;
    fn ep_count(ctx: *mut FzContext, doc: *mut FzDocument) -> c_int;
    fn ep_is_pdf(ctx: *mut FzContext, doc: *mut FzDocument) -> c_int;
    fn ep_page_bounds(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, out: *mut c_float) -> c_int;
    fn ep_metadata(ctx: *mut FzContext, doc: *mut FzDocument, key: *const c_char) -> *mut c_char;
    fn ep_render(
        ctx: *mut FzContext,
        doc: *mut FzDocument,
        number: c_int,
        scale: c_float,
        rotate: c_int,
        cx: c_int,
        cy: c_int,
        cw: c_int,
        ch: c_int,
        w: *mut c_int,
        h: *mut c_int,
    ) -> *mut u8;
    fn ep_chars(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, n: *mut c_int) -> *mut RawChar;
    fn ep_outline_entries(ctx: *mut FzContext, doc: *mut FzDocument, n: *mut c_int) -> *mut RawOutline;
    fn ep_free_outline(v: *mut RawOutline, n: c_int);
    fn ep_links(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, n: *mut c_int) -> *mut RawLink;
    fn ep_free_links(v: *mut RawLink, n: c_int);
    fn ep_pdf_rotate(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, delta: c_int) -> c_int;
    fn ep_pdf_delete(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int) -> c_int;
    fn ep_pdf_rearrange(ctx: *mut FzContext, doc: *mut FzDocument, count: c_int, pages: *const c_int) -> c_int;
    fn ep_pdf_graft(ctx: *mut FzContext, dst: *mut FzDocument, to: c_int, src: *mut FzDocument, from: c_int) -> c_int;
    fn ep_pdf_add_rendered(ctx: *mut FzContext, dst: *mut FzDocument, to: c_int, src: *mut FzDocument, from: c_int) -> c_int;
    fn ep_pdf_unsaved(ctx: *mut FzContext, doc: *mut FzDocument) -> c_int;
    fn ep_pdf_save(ctx: *mut FzContext, doc: *mut FzDocument, path: *const c_char, clean: c_int, strip: c_int) -> c_int;
    fn ep_write_pdf(ctx: *mut FzContext, doc: *mut FzDocument, path: *const c_char) -> c_int;
    fn ep_page_sizes(ctx: *mut FzContext, doc: *mut FzDocument, n: c_int, out: *mut c_float) -> c_int;
    fn ep_pdf_save_plain(ctx: *mut FzContext, doc: *mut FzDocument, path: *const c_char) -> c_int;
    fn ep_pdf_reduce(
        ctx: *mut FzContext,
        src: *const c_char,
        dest: *const c_char,
        dpi: c_int,
        quality: c_int,
        lossy_all: c_int,
    ) -> c_int;
    fn ep_annot_add(
        ctx: *mut FzContext,
        doc: *mut FzDocument,
        number: c_int,
        kind: c_int,
        pts: *const c_float,
        n: c_int,
        rgb: *const c_float,
        opacity: c_float,
        width: c_float,
        text: *const c_char,
        size: c_float,
        font: *const c_char,
        align: c_int,
    ) -> c_int;
    fn ep_annots(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, n: *mut c_int) -> *mut RawAnnot;
    fn ep_free_annots(v: *mut RawAnnot, n: c_int);
    fn ep_annot_delete(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, index: c_int) -> c_int;
    fn ep_apply_redactions(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int) -> c_int;
    fn ep_widgets(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, n: *mut c_int) -> *mut RawWidget;
    fn ep_free_widgets(v: *mut RawWidget, n: c_int);
    fn ep_widget_set(ctx: *mut FzContext, doc: *mut FzDocument, number: c_int, index: c_int, value: *const c_char) -> c_int;
    fn ep_pdf_begin(ctx: *mut FzContext, doc: *mut FzDocument, label: *const c_char) -> c_int;
    fn ep_pdf_end(ctx: *mut FzContext, doc: *mut FzDocument, ok: c_int);
    fn ep_pdf_can(ctx: *mut FzContext, doc: *mut FzDocument, redo: c_int) -> c_int;
    fn ep_pdf_step(ctx: *mut FzContext, doc: *mut FzDocument, redo: c_int) -> c_int;
    fn ep_pdf_journal_pos(ctx: *mut FzContext, doc: *mut FzDocument) -> c_int;
}

fn last_error() -> String {
    // SAFETY: the shim keeps a NUL-terminated thread-local buffer
    unsafe { CStr::from_ptr(ep_last_error()) }.to_string_lossy().into_owned()
}

fn owned(p: *mut c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    // SAFETY: a malloc'd NUL-terminated string of the shim, freed here once
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    // SAFETY: allocated by the shim and freed exactly once, here
    unsafe { ep_free(p.cast()) };
    Some(s)
}

fn text_of(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: not null: a NUL-terminated string of the shim, alive during this copy
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// A negative result of the shim is its last error
fn check(r: c_int) -> Result<(), String> {
    if r < 0 { Err(last_error()) } else { Ok(()) }
}

fn c_string(s: &str) -> Result<CString, String> {
    CString::new(s).map_err(|_| "a path or text holds a NUL byte".to_string())
}

pub fn version() -> String {
    // SAFETY: no precondition: the shim returns a static string
    text_of(unsafe { ep_version() })
}

/// Size of the pages of a reflowable document (EPUB, FB2): points, as a small book page; text size in points
pub const REFLOW: (f32, f32, f32) = (400.0, 600.0, 11.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Char {
    pub c: char,
    pub line: i32,
    pub rect: [f32; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutlineEntry {
    pub level: i32,
    pub page: i32,
    pub y: f32,
    pub title: String,
    pub uri: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub rect: [f32; 4],
    pub page: i32,
    pub y: f32,
    pub uri: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Annot {
    pub kind: i32,
    pub rect: [f32; 4],
    pub contents: String,
    // Free text: font name, size, colour
    pub font: String,
    pub size: f32,
    pub rgb: [f32; 3],
    // 0 left, 1 centre, 2 right
    pub align: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Widget {
    pub kind: i32,
    pub rect: [f32; 4],
    pub name: String,
    pub value: String,
    pub options: Vec<String>,
}

pub struct Pixels {
    pub w: i32,
    pub h: i32,
    pub data: Vec<u8>,
}

/// One `MuPDF` context and its documents, by number
pub struct Mu {
    ctx: *mut FzContext,
    docs: HashMap<u32, *mut FzDocument>,
}

impl Drop for Mu {
    fn drop(&mut self) {
        for (_, d) in self.docs.drain() {
            // SAFETY: `Mu` owns this pointer and drops it once: it was just taken out of (or never put in) `docs`
            unsafe { ep_drop_doc(self.ctx, d) };
        }
        // SAFETY: `Mu` owns this pointer and drops it once: it was just taken out of (or never put in) `docs`
        unsafe { ep_drop_context(self.ctx) };
    }
}

impl Mu {
    pub fn new() -> Result<Mu, String> {
        // SAFETY: no precondition; a null result is checked
        let ctx = unsafe { ep_new_context() };
        if ctx.is_null() { Err(last_error()) } else { Ok(Mu { ctx, docs: HashMap::new() }) }
    }

    fn doc(&self, id: u32) -> Result<*mut FzDocument, String> {
        self.docs.get(&id).copied().ok_or_else(|| format!("no document {id}"))
    }

    pub fn open(&mut self, id: u32, path: &str) -> Result<(), String> {
        let p = c_string(path)?;
        let (w, h, em) = REFLOW;
        // SAFETY: `ctx` is live (owned by `Mu`, used on this thread only); the inputs outlive the call
        let d = unsafe { ep_open(self.ctx, p.as_ptr(), w, h, em) };
        if d.is_null() {
            return Err(last_error());
        }
        if let Some(old) = self.docs.insert(id, d) {
            // SAFETY: `Mu` owns this pointer and drops it once: it was just taken out of (or never put in) `docs`
            unsafe { ep_drop_doc(self.ctx, old) };
        }
        Ok(())
    }

    /// An HTML document on pages of `page` = (width, height, text size) in points; `dir` holds what it refers to
    pub fn open_html(&mut self, id: u32, html: &str, dir: &str, page: (f32, f32, f32)) -> Result<(), String> {
        let dir = c_string(dir)?;
        let (w, h, em) = page;
        // SAFETY: `ctx` is live (owned by `Mu`, used on this thread only); the inputs outlive the call
        let d = unsafe { ep_open_html(self.ctx, html.as_ptr().cast(), html.len(), dir.as_ptr(), w, h, em) };
        if d.is_null() {
            return Err(last_error());
        }
        if let Some(old) = self.docs.insert(id, d) {
            // SAFETY: `Mu` owns this pointer and drops it once: it was just taken out of (or never put in) `docs`
            unsafe { ep_drop_doc(self.ctx, old) };
        }
        Ok(())
    }

    pub fn new_pdf(&mut self, id: u32) -> Result<(), String> {
        // SAFETY: `ctx` is live (owned by `Mu`, used on this thread only); the inputs outlive the call
        let d = unsafe { ep_new_pdf(self.ctx) };
        if d.is_null() {
            return Err(last_error());
        }
        if let Some(old) = self.docs.insert(id, d) {
            // SAFETY: `Mu` owns this pointer and drops it once: it was just taken out of (or never put in) `docs`
            unsafe { ep_drop_doc(self.ctx, old) };
        }
        Ok(())
    }

    pub fn close(&mut self, id: u32) {
        if let Some(d) = self.docs.remove(&id) {
            // SAFETY: `Mu` owns this pointer and drops it once: it was just taken out of (or never put in) `docs`
            unsafe { ep_drop_doc(self.ctx, d) };
        }
    }

    pub fn relayout(&mut self, id: u32, w: f32, h: f32, em: f32) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_relayout(self.ctx, d, w, h, em) })
    }

    pub fn needs_password(&self, id: u32) -> Result<bool, String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let r = unsafe { ep_needs_password(self.ctx, d) };
        check(r).map(|()| r > 0)
    }

    pub fn authenticate(&self, id: u32, password: &str) -> Result<bool, String> {
        let d = self.doc(id)?;
        let p = c_string(password)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let r = unsafe { ep_authenticate(self.ctx, d, p.as_ptr()) };
        check(r).map(|()| r > 0)
    }

    pub fn count(&self, id: u32) -> Result<i32, String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let n = unsafe { ep_count(self.ctx, d) };
        check(n).map(|()| n)
    }

    pub fn is_pdf(&self, id: u32) -> bool {
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        self.doc(id).is_ok_and(|d| unsafe { ep_is_pdf(self.ctx, d) } != 0)
    }

    /// Width and height in points of every page (a PDF without loading its pages); a page that cannot be read gets US Letter
    pub fn page_sizes(&self, id: u32) -> Result<Vec<[f32; 2]>, String> {
        let d = self.doc(id)?;
        let n = self.count(id)?.max(0);
        let mut out = vec![0f32; 2 * usize::try_from(n).unwrap_or(0)];
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_page_sizes(self.ctx, d, n, out.as_mut_ptr()) })?;
        Ok(out.chunks(2).map(|c| if c[0] >= 1.0 && c[1] >= 1.0 { [c[0], c[1]] } else { [612.0, 792.0] }).collect())
    }

    pub fn bounds(&self, id: u32, page: i32) -> Result<[f32; 4], String> {
        let d = self.doc(id)?;
        let mut out = [0f32; 4];
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_page_bounds(self.ctx, d, page, out.as_mut_ptr()) }).map(|()| out)
    }

    pub fn metadata(&self, id: u32, key: &str) -> Option<String> {
        let d = self.doc(id).ok()?;
        let k = c_string(key).ok()?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        owned(unsafe { ep_metadata(self.ctx, d, k.as_ptr()) })
    }

    /// The page at `scale` pixels per point; `clip` = (x, y, w, h) in pixels of the whole page, or the whole page
    pub fn render(&self, id: u32, page: i32, scale: f32, clip: Option<(i32, i32, i32, i32)>) -> Result<Pixels, String> {
        let d = self.doc(id)?;
        let (cx, cy, cw, ch) = clip.unwrap_or((0, 0, 0, 0));
        let (mut w, mut h) = (0, 0);
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let p = unsafe { ep_render(self.ctx, d, page, scale, 0, cx, cy, cw, ch, &raw mut w, &raw mut h) };
        if p.is_null() {
            return Err(last_error());
        }
        let len = usize::try_from(w).unwrap_or(0) * usize::try_from(h).unwrap_or(0) * 4;
        // SAFETY: the shim returns w * h * 4 malloc'd bytes, copied then freed once
        let data = unsafe { std::slice::from_raw_parts(p, len) }.to_vec();
        // SAFETY: allocated by the shim and freed exactly once, here
        unsafe { ep_free(p.cast()) };
        Ok(Pixels { w, h, data })
    }

    pub fn chars(&self, id: u32, page: i32) -> Result<Vec<Char>, String> {
        let d = self.doc(id)?;
        let mut n = 0;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let p = unsafe { ep_chars(self.ctx, d, page, &raw mut n) };
        if p.is_null() {
            return Err(last_error());
        }
        // SAFETY: the shim returned that many initialised records at `p` (checked not null), freed only after this copy
        let raw = unsafe { std::slice::from_raw_parts(p, usize::try_from(n).unwrap_or(0)) };
        let out = raw
            .iter()
            .map(|r| Char {
                c: u32::try_from(r.c).ok().and_then(char::from_u32).unwrap_or('\u{fffd}'),
                line: r.line,
                rect: [r.x0, r.y0, r.x1, r.y1],
            })
            .collect();
        // SAFETY: allocated by the shim and freed exactly once, here
        unsafe { ep_free(p.cast()) };
        Ok(out)
    }

    pub fn outline(&self, id: u32) -> Result<Vec<OutlineEntry>, String> {
        let d = self.doc(id)?;
        let mut n = 0;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let p = unsafe { ep_outline_entries(self.ctx, d, &raw mut n) };
        if p.is_null() {
            return Ok(Vec::new());
        }
        // SAFETY: the shim returned that many initialised records at `p` (checked not null), freed only after this copy
        let raw = unsafe { std::slice::from_raw_parts(p, usize::try_from(n).unwrap_or(0)) };
        let out = raw
            .iter()
            .map(|r| OutlineEntry { level: r.level, page: r.page, y: r.y, title: text_of(r.title), uri: text_of(r.uri) })
            .collect();
        // SAFETY: allocated by the shim and freed exactly once, here
        unsafe { ep_free_outline(p, n) };
        Ok(out)
    }

    pub fn links(&self, id: u32, page: i32) -> Result<Vec<Link>, String> {
        let d = self.doc(id)?;
        let mut n = 0;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let p = unsafe { ep_links(self.ctx, d, page, &raw mut n) };
        if p.is_null() {
            return Err(last_error());
        }
        // SAFETY: the shim returned that many initialised records at `p` (checked not null), freed only after this copy
        let raw = unsafe { std::slice::from_raw_parts(p, usize::try_from(n).unwrap_or(0)) };
        let out =
            raw.iter().map(|r| Link { rect: [r.x0, r.y0, r.x1, r.y1], page: r.page, y: r.y, uri: text_of(r.uri) }).collect();
        // SAFETY: allocated by the shim and freed exactly once, here
        unsafe { ep_free_links(p, n) };
        Ok(out)
    }

    pub fn rotate_page(&mut self, id: u32, page: i32, delta: i32) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_pdf_rotate(self.ctx, d, page, delta) })
    }

    pub fn delete_page(&mut self, id: u32, page: i32) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_pdf_delete(self.ctx, d, page) })
    }

    pub fn rearrange(&mut self, id: u32, pages: &[i32]) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let n = c_int::try_from(pages.len()).map_err(|_| "too many pages".to_string())?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; `pages` holds `n` numbers
        check(unsafe { ep_pdf_rearrange(self.ctx, d, n, pages.as_ptr()) })
    }

    /// Copies page `from` of document `src` into `dst` at `to` (-1: the end): grafted from a PDF, redrawn from anything else
    pub fn copy_page(&mut self, dst: u32, to: i32, src: u32, from: i32) -> Result<(), String> {
        let (d, s) = (self.doc(dst)?, self.doc(src)?);
        let r = if self.is_pdf(src) {
            // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
            unsafe { ep_pdf_graft(self.ctx, d, to, s, from) }
        } else {
            // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
            unsafe { ep_pdf_add_rendered(self.ctx, d, to, s, from) }
        };
        check(r)
    }

    pub fn unsaved(&self, id: u32) -> bool {
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        self.doc(id).is_ok_and(|d| unsafe { ep_pdf_unsaved(self.ctx, d) } != 0)
    }

    pub fn save_pdf(&mut self, id: u32, path: &str, clean: bool, strip: bool) -> Result<(), String> {
        let d = self.doc(id)?;
        let p = c_string(path)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_pdf_save(self.ctx, d, p.as_ptr(), c_int::from(clean), c_int::from(strip)) })
    }

    /// The PDF as it is now (edits included), unencrypted: what "Reduce File Size" works on
    pub fn save_plain(&mut self, id: u32, path: &str) -> Result<(), String> {
        let d = self.doc(id)?;
        let p = c_string(path)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_pdf_save_plain(self.ctx, d, p.as_ptr()) })
    }

    /// One step of the reduction of the PDF file `src` into `dest` (see `ep_pdf_reduce`); needs no open document, so a context
    /// of its own on another thread runs it while the worker keeps rendering
    pub fn reduce_pdf(&mut self, src: &str, dest: &str, dpi: i32, quality: i32, lossy_all: bool) -> Result<(), String> {
        let (s, d) = (c_string(src)?, c_string(dest)?);
        // SAFETY: `ctx` is live (owned by `Mu`); the paths are NUL-terminated C strings alive for the call
        check(unsafe { ep_pdf_reduce(self.ctx, s.as_ptr(), d.as_ptr(), dpi, quality, c_int::from(lossy_all)) })
    }

    pub fn write_pdf(&mut self, id: u32, path: &str) -> Result<(), String> {
        let d = self.doc(id)?;
        let p = c_string(path)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_write_pdf(self.ctx, d, p.as_ptr()) })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_annot(
        &mut self,
        id: u32,
        page: i32,
        kind: i32,
        points: &[f32],
        rgb: [f32; 3],
        opacity: f32,
        width: f32,
        text: &str,
        size: f32,
        font: &str,
        align: i32,
    ) -> Result<i32, String> {
        let d = self.doc(id)?;
        let t = c_string(text)?;
        let f = c_string(font)?;
        let pairs = c_int::try_from(points.len() / 2).map_err(|_| "too many points".to_string())?;
        // SAFETY: `ctx` and `d` are live (owned by `Mu`); `points` holds len / 2 pairs, and the strings outlive the call
        let r = unsafe {
            ep_annot_add(
                self.ctx,
                d,
                page,
                kind,
                points.as_ptr(),
                pairs,
                rgb.as_ptr(),
                opacity,
                width,
                t.as_ptr(),
                size,
                f.as_ptr(),
                align,
            )
        };
        check(r).map(|()| r)
    }

    pub fn annots(&self, id: u32, page: i32) -> Result<Vec<Annot>, String> {
        let d = self.doc(id)?;
        let mut n = 0;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let p = unsafe { ep_annots(self.ctx, d, page, &raw mut n) };
        if p.is_null() {
            return if n == 0 { Ok(Vec::new()) } else { Err(last_error()) };
        }
        // SAFETY: the shim returned that many initialised records at `p` (checked not null), freed only after this copy
        let raw = unsafe { std::slice::from_raw_parts(p, usize::try_from(n).unwrap_or(0)) };
        let out = raw
            .iter()
            .map(|r| Annot {
                kind: r.kind,
                rect: [r.x0, r.y0, r.x1, r.y1],
                contents: text_of(r.contents),
                font: text_of(r.font.as_ptr()),
                size: r.size,
                rgb: r.rgb,
                align: r.align,
            })
            .collect();
        // SAFETY: allocated by the shim and freed exactly once, here
        unsafe { ep_free_annots(p, n) };
        Ok(out)
    }

    pub fn delete_annot(&mut self, id: u32, page: i32, index: i32) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_annot_delete(self.ctx, d, page, index) })
    }

    /// Redacts page `page`: the boxes `rects` (corners in points, two per box) added to the redaction boxes already there,
    /// then everything under them removed, as one step of Undo. `MuPDF`'s removal is checked (the text under the boxes gone,
    /// the text around them still there and in place); when it failed (`MuPDF` 1.28 misplaces text drawn with TL and T* when it
    /// rewrites a page), the step is undone and the page is redacted as a picture instead: rendered at 300 dpi with the boxes
    /// burned into its pixels, nothing left under them. Some(true) when the page became a picture, Some(false) when the text
    /// was redacted in place, None when there was no box.
    pub fn redact(&mut self, id: u32, page: i32, rects: &[[f32; 4]]) -> Result<Option<bool>, String> {
        let mut boxes: Vec<[f32; 4]> = self.annots(id, page)?.iter().filter(|a| a.kind == 12).map(|a| a.rect).collect();
        boxes.extend_from_slice(rects);
        if boxes.is_empty() {
            return Ok(None);
        }
        let before = self.chars(id, page).unwrap_or_default();
        self.edit(id, "Redact", |mu| {
            for r in rects {
                mu.add_annot(id, page, 9, r, [0.0, 0.0, 0.0], 1.0, 0.0, "", 0.0, "", 0)?;
            }
            mu.apply_redactions(id, page)
        })?;
        let after = self.chars(id, page).unwrap_or_default();
        if redaction_held(&before, &after, &boxes) {
            return Ok(Some(false));
        }
        log::warn!(
            "redaction of page {page}: MuPDF left text under a box or moved the text around it; the page becomes a picture"
        );
        self.undo(id, false)?;
        self.edit(id, "Redact", |mu| mu.redact_as_picture(id, page, &boxes))?;
        Ok(Some(true))
    }

    /// Replaces page `page` by its picture at 300 dpi with `boxes` painted black into the pixels (the same size on paper)
    fn redact_as_picture(&mut self, id: u32, page: i32, boxes: &[[f32; 4]]) -> Result<(), String> {
        let b = self.bounds(id, page)?;
        let scale = 300.0 / 72.0;
        let px = self.render(id, page, scale, None)?;
        let (w, h) = (u32::try_from(px.w).unwrap_or(0), u32::try_from(px.h).unwrap_or(0));
        let mut img = image::RgbaImage::from_raw(w, h, px.data).ok_or("bad rendering")?;
        for r in boxes {
            // Not negative (max), and saturating above u32::MAX before the min: the cast cannot go wrong
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let to = |v: f32, o: f32, max: u32| (((v - o) * scale).round().max(0.0) as u32).min(max);
            let (x0, y0, x1, y1) = (to(r[0], b[0], w), to(r[1], b[1], h), to(r[2], b[0], w), to(r[3], b[1], h));
            for y in y0..y1 {
                for x in x0..x1 {
                    img.put_pixel(x, y, image::Rgba([0, 0, 0, 255]));
                }
            }
        }
        // A JPEG that says 300 dpi: MuPDF opens it as a page of the original size
        let jpg = std::env::temp_dir().join(format!("epreuve-redact-{}-{page}.jpg", std::process::id()));
        {
            let f = std::fs::File::create(&jpg).map_err(|e| e.to_string())?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 92);
            enc.set_pixel_density(image::codecs::jpeg::PixelDensity::dpi(300));
            image::DynamicImage::ImageRgba8(img).to_rgb8().write_with_encoder(enc).map_err(|e| e.to_string())?;
        }
        let tmp = u32::MAX - 20;
        let r = (|| {
            self.open(tmp, &jpg.display().to_string())?;
            self.copy_page(id, page, tmp, 0)?;
            self.delete_page(id, page + 1)
        })();
        self.close(tmp);
        let _ = std::fs::remove_file(&jpg);
        r
    }

    pub fn apply_redactions(&mut self, id: u32, page: i32) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_apply_redactions(self.ctx, d, page) })
    }

    pub fn widgets(&self, id: u32, page: i32) -> Result<Vec<Widget>, String> {
        let d = self.doc(id)?;
        let mut n = 0;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        let p = unsafe { ep_widgets(self.ctx, d, page, &raw mut n) };
        if p.is_null() {
            return if n == 0 { Ok(Vec::new()) } else { Err(last_error()) };
        }
        // SAFETY: the shim returned that many initialised records at `p` (checked not null), freed only after this copy
        let raw = unsafe { std::slice::from_raw_parts(p, usize::try_from(n).unwrap_or(0)) };
        let out = raw
            .iter()
            .map(|r| Widget {
                kind: r.kind,
                rect: [r.x0, r.y0, r.x1, r.y1],
                name: text_of(r.name),
                value: text_of(r.value),
                options: text_of(r.options).lines().map(String::from).filter(|s| !s.is_empty()).collect(),
            })
            .collect();
        // SAFETY: allocated by the shim and freed exactly once, here
        unsafe { ep_free_widgets(p, n) };
        Ok(out)
    }

    /// Runs an edit of a PDF as one step of its undo journal (abandoned when it fails)
    pub fn edit<R>(&mut self, id: u32, label: &str, f: impl FnOnce(&mut Mu) -> Result<R, String>) -> Result<R, String> {
        let d = self.doc(id)?;
        let l = c_string(label)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_pdf_begin(self.ctx, d, l.as_ptr()) })?;
        let r = f(self);
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        unsafe { ep_pdf_end(self.ctx, d, c_int::from(r.is_ok())) };
        r
    }

    pub fn can_undo(&self, id: u32, redo: bool) -> bool {
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        self.doc(id).is_ok_and(|d| unsafe { ep_pdf_can(self.ctx, d, c_int::from(redo)) } > 0)
    }

    /// Steps done in the undo journal (-1: unknown): equal before and after means nothing was edited in between
    pub fn journal_pos(&self, id: u32) -> i32 {
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        self.doc(id).map_or(-1, |d| unsafe { ep_pdf_journal_pos(self.ctx, d) })
    }

    pub fn undo(&mut self, id: u32, redo: bool) -> Result<(), String> {
        let d = self.doc(id)?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_pdf_step(self.ctx, d, c_int::from(redo)) })
    }

    /// Sets a text or choice field; `None` toggles a check box or radio button
    pub fn set_widget(&mut self, id: u32, page: i32, index: i32, value: Option<&str>) -> Result<(), String> {
        let d = self.doc(id)?;
        let v = value.map(c_string).transpose()?;
        // SAFETY: `ctx` and `d` are live: `Mu` owns them and frees them only in `close` and `drop`; the other arguments outlive the call
        check(unsafe { ep_widget_set(self.ctx, d, page, index, v.as_ref().map_or(std::ptr::null(), |v| v.as_ptr())) })
    }
}

/// Whether a redaction did what it should, from the characters of the page before and after it: the characters under the
/// boxes (their middle inside one) are gone, and those clear of every box are all still there, in the same order and in the
/// same place (within 2 points). Characters across the edge of a box may go or stay. Spaces are not counted.
pub fn redaction_held(before: &[Char], after: &[Char], boxes: &[[f32; 4]]) -> bool {
    let inside = |c: &Char| {
        let (x, y) = (f32::midpoint(c.rect[0], c.rect[2]), f32::midpoint(c.rect[1], c.rect[3]));
        boxes.iter().any(|b| x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3])
    };
    let touches = |c: &Char| boxes.iter().any(|b| c.rect[0] < b[2] && c.rect[2] > b[0] && c.rect[1] < b[3] && c.rect[3] > b[1]);
    // What should remain: (character, whether it must)
    let expected: Vec<(&Char, bool)> =
        before.iter().filter(|c| !c.c.is_whitespace() && !inside(c)).map(|c| (c, !touches(c))).collect();
    let near = |a: &Char, b: &Char| (0..4).all(|i| (a.rect[i] - b.rect[i]).abs() <= 2.0);
    let mut i = 0;
    for c in after.iter().filter(|c| !c.c.is_whitespace()) {
        // Skip the optional ones that went
        loop {
            let Some((e, must)) = expected.get(i) else { return false };
            if e.c == c.c && near(e, c) {
                i += 1;
                break;
            }
            if *must {
                return false;
            }
            i += 1;
        }
    }
    expected[i..].iter().all(|(_, must)| !must)
}

// Test pages and pixels: small numbers
#[cfg(test)]
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    /// The sizes read from the page tree are those of the loaded pages (crop box, rotation), for every kind of page
    #[test]
    fn page_sizes_match_the_loaded_pages() {
        let dir = std::env::temp_dir().join(format!("epreuve-sizes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("p.png");
        image::RgbImage::from_pixel(300, 200, image::Rgb([200, 10, 10])).save(&png).unwrap();
        let mut mu = Mu::new().unwrap();
        mu.open(1, &png.display().to_string()).unwrap();
        mu.new_pdf(2).unwrap();
        for _ in 0..3 {
            mu.copy_page(2, -1, 1, 0).unwrap();
        }
        mu.rotate_page(2, 1, 90).unwrap();
        let pdf = dir.join("p.pdf");
        mu.save_pdf(2, &pdf.display().to_string(), false, false).unwrap();
        mu.open(3, &pdf.display().to_string()).unwrap();
        let sizes = mu.page_sizes(3).unwrap();
        assert_eq!(sizes.len(), 3);
        for (i, s) in sizes.iter().enumerate() {
            let b = mu.bounds(3, i as i32).unwrap();
            assert!((s[0] - (b[2] - b[0])).abs() < 0.01 && (s[1] - (b[3] - b[1])).abs() < 0.01, "page {i}: {s:?} vs {b:?}");
        }
        assert!(sizes[1][0] < sizes[1][1] && sizes[0][0] > sizes[0][1], "the turned page is upright: {sizes:?}");
        // A picture is not a PDF: its page is loaded
        assert_eq!(mu.page_sizes(1).unwrap().len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The journal position moves with each edit and back with Undo: what tells that nothing was edited between the reopening
    /// of a text block and its new text
    #[test]
    fn journal_position_follows_edits() {
        let mut mu = Mu::new().unwrap();
        mu.new_pdf(1).unwrap();
        let png = std::env::temp_dir().join(format!("epreuve-journal-{}.png", std::process::id()));
        image::RgbImage::from_pixel(100, 100, image::Rgb([255, 255, 255])).save(&png).unwrap();
        mu.open(2, &png.display().to_string()).unwrap();
        mu.edit(1, "Add", |mu| mu.copy_page(1, -1, 2, 0)).unwrap();
        let p0 = mu.journal_pos(1);
        mu.edit(1, "Text", |mu| {
            mu.add_annot(1, 0, 7, &[10.0, 10.0, 60.0, 30.0], [1.0, 0.0, 0.0], 1.0, 0.0, "Hi", 12.0, "Helv", 0).map(|_| ())
        })
        .unwrap();
        assert_eq!(mu.journal_pos(1), p0 + 1);
        mu.undo(1, false).unwrap();
        assert_eq!(mu.journal_pos(1), p0);
        std::fs::remove_file(png).unwrap();
    }

    /// A one-page PDF of Helvetica text drawn by `body` (its content stream)
    fn text_pdf(path: &std::path::Path, body: &str) {
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_string(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents 5 0 R >>"
                .to_string(),
            format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len()),
        ];
        let mut pdf = String::from("%PDF-1.4\n");
        let mut offs = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offs.push(pdf.len());
            let _ = write!(pdf, "{} 0 obj\n{o}\nendobj\n", i + 1);
        }
        let x = pdf.len();
        let _ = write!(pdf, "xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1);
        for o in offs {
            let _ = writeln!(pdf, "{o:010} 00000 n ");
        }
        let _ = write!(pdf, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{x}\n%%EOF\n", objs.len() + 1);
        std::fs::write(path, pdf).unwrap();
    }

    /// Redacts "900" in a PDF whose text is drawn by `body`; whether the page became a picture, and the text after
    fn redact_900(body: &str) -> (bool, String) {
        let dir = std::env::temp_dir().join(format!("epreuve-redact-t-{}-{}", std::process::id(), body.len()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("lease.pdf");
        text_pdf(&src, body);
        let mut mu = Mu::new().unwrap();
        mu.open(1, &src.display().to_string()).unwrap();
        let text = |mu: &Mu, id| mu.chars(id, 0).unwrap().iter().map(|c| c.c).collect::<String>();
        let before = text(&mu, 1);
        let chars = mu.chars(1, 0).unwrap();
        let at = before.find("900").unwrap();
        let (a, b) = (chars[at].rect, chars[at + 2].rect);
        let picture = mu.redact(1, 0, &[[a[0] + 0.5, a[1] + 1.0, b[2] - 0.5, b[3] - 1.0]]).unwrap().unwrap();
        let out = dir.join("out.pdf");
        mu.save_pdf(1, &out.display().to_string(), false, false).unwrap();
        mu.open(2, &out.display().to_string()).unwrap();
        let after = text(&mu, 2);
        // The page is still drawn (dark pixels besides the box) and its size kept
        let px = mu.render(2, 0, 1.0, None).unwrap();
        assert_eq!((px.w, px.h), (612, 792));
        let dark = (0..px.h as usize).filter(|y| (0..px.w as usize).any(|x| px.data[(y * px.w as usize + x) * 4] < 100)).count();
        assert!(dark > 25, "the page is drawn ({dark} dark rows)");
        std::fs::remove_dir_all(dir).unwrap();
        (picture, after)
    }

    /// Text drawn line by line (Td, what most writers do): redacted in place, the rest of the text kept
    #[test]
    fn a_redaction_removes_only_what_is_under_it() {
        let (picture, after) =
            redact_900("BT /F1 14 Tf 72 682 Td (The rent is 900 euros per month.) Tj 0 -18 Td (Signed in Paris.) Tj ET");
        assert!(!picture);
        assert!(!after.contains("900"), "{after}");
        assert!(
            after.contains("The rent is") && after.contains("euros per month.") && after.contains("Signed in Paris."),
            "{after}"
        );
    }

    /// Text drawn with a leading and T* / ' (`ReportLab` and many generators): `MuPDF` 1.28 sends the lines off the page when it
    /// rewrites it, so the page is redacted as a picture: nothing under the box, the page still readable
    #[test]
    fn a_redaction_mupdf_gets_wrong_becomes_a_picture() {
        let (picture, after) =
            redact_900("BT /F1 14 Tf 72 700 Td 18 TL (The rent is 900 euros per month.) ' (Signed in Paris.) ' ET");
        assert!(picture);
        assert!(!after.contains("900"), "no text left: {after}");
    }

    /// `EPREUVE_BENCH=FILE cargo test --release bench_page_sizes -- --ignored --nocapture`
    #[test]
    #[ignore = "a benchmark on a file given by EPREUVE_BENCH"]
    fn bench_page_sizes() {
        let path = std::env::var("EPREUVE_BENCH").unwrap();
        let mut mu = Mu::new().unwrap();
        mu.open(1, &path).unwrap();
        let n = mu.count(1).unwrap();
        let t = std::time::Instant::now();
        let fast = mu.page_sizes(1).unwrap();
        let t_fast = t.elapsed();
        mu.open(2, &path).unwrap();
        let t = std::time::Instant::now();
        let slow: Vec<_> = (0..n).map(|i| mu.bounds(2, i).unwrap()).collect();
        let t_slow = t.elapsed();
        println!("{n} pages: page tree {t_fast:?}, loaded pages {t_slow:?}");
        assert_eq!(fast.len(), slow.len());
    }
}
