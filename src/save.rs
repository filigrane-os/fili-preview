// Saving over a file the user opened: the new version is written next to it first, then swapped in by one fili-tx transaction
// (the original goes to the Trash, the new file takes its name), so `fili-tx undo` gives the original back. A file that
// fili-tx cannot handle (not on the home volume, no fili-tx) is replaced by a rename, after a copy of the original kept in
// the state folder of Épreuve.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A hidden file next to `original` to write the new version into (same folder: the final rename stays on one volume)
pub fn sibling_temp(original: &Path) -> PathBuf {
    let dir = original.parent().unwrap_or(Path::new("/"));
    let name = original.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = original.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut n = std::process::id();
    loop {
        let p = dir.join(format!(".{name}.epreuve-{n}{ext}"));
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

fn fili_tx(args: &[&str]) -> Result<String, String> {
    let out = Command::new("fili-tx").args(args).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// The id of the transaction in an answer of fili-tx ("tx 20261128-101500-1234: 2 changes")
fn tx_id(answer: &str) -> Option<String> {
    answer.split_whitespace().nth(1).map(|s| s.trim_end_matches(':').to_string()).filter(|s| !s.is_empty())
}

/// Puts `written` in place of `original`; Some(transaction id) when fili-tx did it (undo gives the original back)
pub fn swap_in(original: &Path, written: &Path, backups: &Path) -> Result<Option<String>, String> {
    let (o, w) = (original.display().to_string(), written.display().to_string());
    if crate::files::program_exists("fili-tx") {
        let name = original.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let begun = fili_tx(&["begin", &format!("Épreuve: save {name}")]);
        if begun.is_ok() && fili_tx(&["trash", &o]).is_ok() {
            match fili_tx(&["mv", &w, &o]) {
                Ok(answer) => {
                    let _ = fili_tx(&["commit"]);
                    return Ok(tx_id(&answer).or_else(|| begun.ok().and_then(|b| tx_id(&b))));
                }
                Err(e) => {
                    // The original is in the Trash and the new file did not take its place: put everything back
                    let _ = fili_tx(&["undo"]);
                    return Err(e);
                }
            }
        }
        let _ = fili_tx(&["commit"]);
    }
    // Without fili-tx: a copy of the original first, then the new file by a rename (atomic on one volume)
    let _ = std::fs::create_dir_all(backups);
    let keep = crate::files::temp_file(
        backups,
        original.extension().map(|e| e.to_string_lossy().into_owned()).as_deref().unwrap_or("bak"),
    );
    std::fs::copy(original, &keep).map_err(|e| e.to_string())?;
    std::fs::rename(written, original).map_err(|e| e.to_string())?;
    Ok(None)
}

/// A new file written by Épreuve (Save As, Export, Extract): registered with fili-tx so that `fili-tx undo` removes it
pub fn made(path: &Path) {
    if crate::files::program_exists("fili-tx") {
        let _ = fili_tx(&["made", &path.display().to_string()]);
        let _ = fili_tx(&["commit"]);
    }
}

/// Moves `paths` to the Trash in one fili-tx transaction (`fili-tx undo` brings them all back), or by `gio trash` without
/// fili-tx; how many went
pub fn trash_all(paths: &[String], label: &str) -> Result<usize, String> {
    if paths.is_empty() {
        return Ok(0);
    }
    if crate::files::program_exists("fili-tx") {
        fili_tx(&["begin", label])?;
        let mut n = 0;
        let mut err = None;
        for p in paths {
            match fili_tx(&["trash", p]) {
                Ok(_) => n += 1,
                Err(e) => err = Some(e),
            }
        }
        let _ = fili_tx(&["commit"]);
        return match err {
            Some(e) if n == 0 => Err(e),
            _ => Ok(n),
        };
    }
    let out = Command::new("gio").arg("trash").args(paths).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if out.status.success() { Ok(paths.len()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// Undoes the transaction `id` of a save if it is still the latest one (nothing else changed files since)
pub fn undo_save(id: &str) -> Result<(), String> {
    if latest_tx(&fili_tx(&["status"])?).as_deref() != Some(id) {
        return Err(crate::i18n::tr("Other changes of files came after this save: use fili-tx undo yourself").to_string());
    }
    fili_tx(&["undo"]).map(|_| ())
}

/// The newest transaction of `fili-tx status` ("open: ID" first when one is open, then "ID  state  N changes  label" lines,
/// newest first)
fn latest_tx(status: &str) -> Option<String> {
    status
        .lines()
        .find(|l| !l.starts_with("open:") && !l.trim().is_empty())
        .and_then(|l| l.split_whitespace().next())
        .map(String::from)
}

// The swap test empties PATH for a moment (std::env::set_var is unsafe)
#[cfg(test)]
#[allow(unsafe_code)]
mod tests {
    use super::*;

    #[test]
    fn a_temporary_sibling_is_hidden_and_keeps_the_extension() {
        let p = sibling_temp(Path::new("/tmp/report.pdf"));
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with(".report.pdf.epreuve-") && p.extension().is_some_and(|e| e == "pdf"), "{name}");
        assert_eq!(p.parent(), Some(Path::new("/tmp")));
    }

    #[test]
    fn the_latest_transaction() {
        let status = "open: 20261110-114948\n20261110-114948  open  25 changes  auto\n20261109-213941  committed  4 changes  x\n";
        assert_eq!(latest_tx(status).as_deref(), Some("20261110-114948"));
        assert_eq!(latest_tx("20261109-213941  committed  4 changes  x\n").as_deref(), Some("20261109-213941"));
        assert_eq!(latest_tx(""), None);
    }

    #[test]
    fn transaction_ids() {
        assert_eq!(tx_id("tx 20261128-1015-42: 2 changes").as_deref(), Some("20261128-1015-42"));
        assert_eq!(tx_id(""), None);
    }

    #[test]
    fn without_fili_tx_the_original_is_kept_aside() {
        let dir = std::env::temp_dir().join(format!("epreuve-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (orig, new, backups) = (dir.join("a.pdf"), dir.join("new.pdf"), dir.join("backups"));
        std::fs::write(&orig, "old").unwrap();
        std::fs::write(&new, "new").unwrap();
        // PATH without fili-tx
        let path = std::env::var_os("PATH");
        // SAFETY: the other tests read the environment only through std (env::var, Command), which takes the same lock as
        // set_var; none reads PATH from C code
        unsafe { std::env::set_var("PATH", "/nonexistent") };
        let r = swap_in(&orig, &new, &backups);
        if let Some(p) = path {
            // SAFETY: as above
            unsafe { std::env::set_var("PATH", p) };
        }
        assert_eq!(r, Ok(None));
        assert_eq!(std::fs::read_to_string(&orig).unwrap(), "new");
        let kept: Vec<_> = std::fs::read_dir(&backups).unwrap().flatten().collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(std::fs::read_to_string(kept[0].path()).unwrap(), "old");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
