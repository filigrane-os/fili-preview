// Files and the desktop around Épreuve: URLs, the pictures of a folder, the clipboard (wl-clipboard), printing (CUPS `lp`), the
// recent files and last pages, temporary exports, and the context file the assistant reads (docs/api.md of Filigrane).
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn program_exists(name: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

/// A file:// URL for a path: every byte a URL would misread (space, #, ?, %, non-ASCII) is percent-encoded
pub fn file_url(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~!$&'()*+,;=:@".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Natural order ("2.png" before "10.png"), case ignored, like Casier
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut n = String::new();
                while let Some(c) = x.peek().copied().filter(char::is_ascii_digit) {
                    n.push(c);
                    x.next();
                }
                let mut m = String::new();
                while let Some(d) = y.peek().copied().filter(char::is_ascii_digit) {
                    m.push(d);
                    y.next();
                }
                let (n, m) = (n.trim_start_matches('0'), m.trim_start_matches('0'));
                let o = n.len().cmp(&m.len()).then_with(|| n.cmp(m));
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// The pictures of the folder of `path` (itself included), in natural order, hidden files left out
pub fn siblings(path: &Path) -> Vec<String> {
    let Some(dir) = path.parent() else { return Vec::new() };
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<String> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))
                && crate::doc::kind_of_name(p) == Some(crate::doc::Kind::Image)
        })
        .map(|p| p.display().to_string())
        .collect();
    v.sort_by(|a, b| natural_cmp(a, b));
    v
}

/// Gives `data` to wl-copy (of the type `mime`, else text); it serves the clipboard by itself afterwards
pub fn wl_copy(data: &[u8], mime: Option<&str>) -> bool {
    let mut cmd = Command::new("wl-copy");
    if let Some(m) = mime {
        cmd.args(["--type", m]);
    }
    let Ok(mut child) = cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return false };
    let ok = child.stdin.take().is_some_and(|mut s| s.write_all(data).is_ok());
    std::thread::spawn(move || child.wait());
    ok
}

pub fn mime_of(path: &Path) -> &'static str {
    match path.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}

pub fn copy_file_to_clipboard(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|data| wl_copy(&data, Some(mime_of(path))))
}

/// The image on the clipboard written as a PNG in `dir`; None when the clipboard holds no image
pub fn paste_image(dir: &Path) -> Option<String> {
    let types = Command::new("wl-paste").arg("--list-types").stderr(Stdio::null()).output().ok()?;
    let types = String::from_utf8_lossy(&types.stdout);
    let mime =
        ["image/png", "image/jpeg", "image/webp", "image/gif"].into_iter().find(|m| types.lines().any(|l| l.trim() == *m))?;
    let out = Command::new("wl-paste").args(["--no-newline", "--type", mime]).stderr(Stdio::null()).output().ok()?;
    if out.stdout.is_empty() {
        return None;
    }
    let ext = mime.rsplit('/').next().unwrap_or("png");
    let path = temp_file(dir, ext);
    std::fs::write(&path, out.stdout).ok()?;
    Some(path.display().to_string())
}

/// A new file name in `dir` with this extension: the time, so that a list of them reads in order
pub fn temp_file(dir: &Path, ext: &str) -> PathBuf {
    let _ = std::fs::create_dir_all(dir);
    // Old temporary files go after a day
    if let Ok(read) = std::fs::read_dir(dir) {
        let day = std::time::Duration::from_secs(86400);
        for e in read.flatten() {
            if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a > day)) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let ext = ext.trim_start_matches('.');
    let mut n = 0;
    loop {
        let p = dir.join(format!(
            "{}-{:03}{}.{ext}",
            now.as_secs(),
            now.subsec_millis(),
            if n > 0 { format!("-{n}") } else { String::new() }
        ));
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

/// Sends a file to the default printer with CUPS; Err with what `lp` said
pub fn print(path: &Path, copies: i32) -> Result<(), String> {
    if !program_exists("lp") {
        return Err(crate::i18n::tr("Printing needs CUPS (the lp command)").to_string());
    }
    let out = Command::new("lp")
        .arg("-n")
        .arg(copies.to_string())
        .arg("--")
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

// ---- Context for the assistant ---------------------------------------------------------------------------------------

const ABOUT: &str = "Document and image viewer (Épreuve, fili-preview). location = the file shown, kind = paged (PDF, EPUB, CBZ...), image, text, markdown or code; \
page / page_count = the page on screen (1-based); selection = the text the user selected; tabs = the other open files. \
Read a document with the shell (pdftotext is not needed: `fili-preview ctl text FROM TO` prints the text of pages FROM..TO of the current tab, 1-based). \
Commands: fili-preview ctl open FILE | page N | zoom fit-width|fit-page|actual|PERCENT | action NAME (the menu: rotate-left, delete-page, export-pdf, print, inspector...) | state | actions. \
Never save, delete pages or overwrite a file on your own: edits are the user's decision; files change through fili-tx (fili-tx undo reverts).";

fn context_file() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("fili/context");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(format!("{}.json", std::process::id())))
}

/// Writes the context (the application's own keys as a JSON object, merged with app, pid, about), or removes it ("")
pub fn publish_context(own: &str) {
    let Some(file) = context_file() else { return };
    if own.trim().is_empty() {
        let _ = std::fs::remove_file(file);
        return;
    }
    let mut v: serde_json::Value = serde_json::from_str(own).unwrap_or_else(|_| serde_json::json!({}));
    let Some(o) = v.as_object_mut() else { return };
    o.insert("app".into(), "Épreuve".into());
    o.insert("pid".into(), std::process::id().into());
    o.insert("about".into(), ABOUT.into());
    // A context is a summary: the selected text is cut to stay far under the 64 KiB of the contract
    if let Some(serde_json::Value::String(s)) = o.get_mut("selection")
        && s.len() > 16000
    {
        let mut cut = 16000;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
        s.push('…');
    }
    let tmp = file.with_extension("json.tmp");
    if std::fs::write(&tmp, v.to_string() + "\n").is_ok() {
        let _ = std::fs::rename(tmp, file);
    }
}

// ---- Recent files and last pages -------------------------------------------------------------------------------------

const RECENTS: &str = "recent";
const MAX_RECENTS: usize = 30;

fn read_recents(dir: &Path) -> Vec<(String, i32)> {
    std::fs::read_to_string(dir.join(RECENTS))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (page, path) = l.split_once('\t')?;
            Some((path.to_string(), page.parse().ok()?))
        })
        .collect()
}

pub fn recents(dir: &Path) -> Vec<String> {
    read_recents(dir).into_iter().map(|(p, _)| p).filter(|p| Path::new(p).is_file()).collect()
}

pub fn last_page(dir: &Path, path: &str) -> i32 {
    read_recents(dir).into_iter().find(|(p, _)| p == path).map_or(0, |(_, n)| n)
}

/// Puts `path` first in the recent files, with the page it was left at
pub fn remember(dir: &Path, path: &str, page: i32) {
    if path.is_empty() || path.contains(['\n', '\t']) || path.starts_with(&dir.display().to_string()) {
        return;
    }
    let mut list = read_recents(dir);
    list.retain(|(p, _)| p != path);
    list.insert(0, (path.to_string(), page.max(0)));
    list.truncate(MAX_RECENTS);
    let text: String = list.iter().map(|(p, n)| format!("{n}\t{p}\n")).collect();
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(dir.join(RECENTS), text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_escape_what_a_url_would_misread() {
        assert_eq!(file_url("/a b/c#1?.pdf"), "file:///a%20b/c%231%3F.pdf");
        assert_eq!(file_url("/é.png"), "file:///%C3%A9.png");
    }

    #[test]
    fn natural_order() {
        let mut v = vec!["img10.png", "img2.png", "Img1.png", "a.png"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, vec!["a.png", "Img1.png", "img2.png", "img10.png"]);
    }

    #[test]
    fn recent_files_keep_their_page() {
        let dir = std::env::temp_dir().join(format!("epreuve-recent-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = dir.join("doc.pdf");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&f, "x").unwrap();
        let state = dir.join("state");
        remember(&state, &f.display().to_string(), 4);
        remember(&state, "/gone.pdf", 1);
        remember(&state, &f.display().to_string(), 7);
        assert_eq!(last_page(&state, &f.display().to_string()), 7);
        // A file that no longer exists is not offered
        assert_eq!(recents(&state), vec![f.display().to_string()]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

// ---- Screenshots -----------------------------------------------------------------------------------------------------

/// The pattern of niri's `screenshot-path` in its configuration (the first one not commented out), if any
fn niri_screenshot_pattern() -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let dir = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    let text = std::fs::read_to_string(format!("{dir}/niri/config.kdl")).ok()?;
    text.lines().map(str::trim).find_map(|l| {
        let rest = l.strip_prefix("screenshot-path")?.trim();
        rest.strip_prefix('"')?.split('"').next().map(String::from)
    })
}

/// The %Y %m %d %H %M %S of a pattern, in local time
pub fn strftime(pattern: &str, t: &libc::tm) -> String {
    pattern
        .replace("%Y", &format!("{:04}", t.tm_year + 1900))
        .replace("%m", &format!("{:02}", t.tm_mon + 1))
        .replace("%d", &format!("{:02}", t.tm_mday))
        .replace("%H", &format!("{:02}", t.tm_hour))
        .replace("%M", &format!("{:02}", t.tm_min))
        .replace("%S", &format!("{:02}", t.tm_sec))
}

fn local_now() -> libc::tm {
    let now = unsafe { libc::time(std::ptr::null_mut()) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&now, &mut tm) };
    tm
}

/// Where an annotated screenshot is saved: the folder of `[markup] screenshots`, else niri's screenshot path, else
/// ~/Pictures/Screenshots; the name follows niri's pattern ("Screenshot from 2026-11-28 10-15-00.png"), never an existing file
pub fn screenshot_path(folder_setting: Option<String>) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    let expand = |p: &str| if let Some(r) = p.strip_prefix("~/") { format!("{home}/{r}") } else { p.to_string() };
    let pattern = niri_screenshot_pattern()
        .map(|p| expand(&p))
        .unwrap_or_else(|| format!("{home}/Pictures/Screenshots/Screenshot from %Y-%m-%d %H-%M-%S.png"));
    let mut path = PathBuf::from(strftime(&pattern, &local_now()));
    if let Some(dir) = folder_setting.filter(|d| !d.trim().is_empty()) {
        path = PathBuf::from(expand(dir.trim())).join(path.file_name().unwrap_or_default());
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let (stem, ext) = (
        path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        path.extension().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "png".into()),
    );
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = path.with_file_name(format!("{stem} ({n}).{ext}"));
    }
    path
}

#[cfg(test)]
mod screenshot_tests {
    use super::*;

    #[test]
    fn patterns_take_the_time() {
        let mut t: libc::tm = unsafe { std::mem::zeroed() };
        (t.tm_year, t.tm_mon, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec) = (126, 10, 28, 9, 5, 7);
        assert_eq!(strftime("Shot %Y-%m-%d %H-%M-%S.png", &t), "Shot 2026-11-28 09-05-07.png");
    }
}

/// What the clipboard holds now, to see it change: its types and the size and hash of its picture (None without one)
pub fn clipboard_picture() -> Option<(usize, u64)> {
    use std::hash::{Hash, Hasher};
    let types = Command::new("wl-paste").arg("--list-types").stderr(Stdio::null()).output().ok()?;
    if !String::from_utf8_lossy(&types.stdout).lines().any(|l| l.trim() == "image/png") {
        return None;
    }
    let out = Command::new("wl-paste").args(["--no-newline", "--type", "image/png"]).stderr(Stdio::null()).output().ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    out.stdout.hash(&mut h);
    Some((out.stdout.len(), h.finish()))
}

/// `fili-preview --shot`: niri's screenshot tool, then the new picture of the clipboard (true when one came within a minute;
/// Esc in niri's tool gives none)
pub fn take_screenshot() -> bool {
    let before = clipboard_picture();
    let started = Command::new("niri").args(["msg", "action", "screenshot"]).stdin(Stdio::null()).stdout(Stdio::null()).status();
    if !started.is_ok_and(|s| s.success()) {
        return false;
    }
    for _ in 0..240 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        let now = clipboard_picture();
        if now.is_some() && now != before {
            return true;
        }
    }
    false
}
