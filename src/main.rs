// fili-preview: Épreuve, the document and image viewer of Filigrane. `fili-preview [FILE...]` opens the files in tabs of the one
// window: a second launch hands its files to the window already open (through its ctl socket) and exits. `ctl` sends commands to
// an open window (the menu of the fili-bar, the assistant, the tests).
use fili_ui as _;

// The cxx-qt bridge: its generated glue is unsafe by nature (cxx-qt-build accepts no attribute on the bridge itself, hence
// on the module); the hand-written unsafe is the painted item (a QPainter pointer from Qt), each block with its SAFETY. The
// generated constructor returns a Box and takes its arguments by value; the QML invokables take what QML passes (many
// arguments). Geometry crosses between Qt's f64, i32 pixels and f32 points, bounded by the window and the page.
#[allow(
    unsafe_code,
    clippy::unnecessary_box_returns,
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
mod bridge;
mod compare;
mod ctl;
mod doc;
mod files;
mod i18n;
mod imageops;
mod inspect;
mod logs;
mod ocr;
mod printable;
mod printing;
mod reduce;
mod save;
mod table;
mod text;
mod theme;
mod window;
// The FFI calls without a safe wrapper (libc, a Qt symbol): the only unsafe code outside the cxx-qt bridge
#[allow(unsafe_code)]
mod sys;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

const USAGE: &str = "Usage: fili-preview [--no-header] [--no-footer] [--clipboard | --shot] [--new-window] [FILE...]   open files (the clipboard picture, a new screenshot) in Épreuve
       fili-preview --reduce MB FILE [DEST]   a copy of a PDF or picture under MB megabytes (default DEST: \"FILE (reduced)\")
       fili-preview print [--title TITLE] [--app APP_ID] [--remove] FILE...   the Print panel for files (PDF, HTML, picture, text), one job
       fili-preview ctl [--pid PID] open FILE | print JSON | action NAME [ARG] | state | actions | page N | zoom VALUE | search TEXT | text [FROM [TO]] | compare MODE [PAGE] | grab FILE";

/// The files of the command line (absolute paths), without the options
pub fn files_of(args: &[String]) -> Vec<String> {
    let cwd = std::env::current_dir().unwrap_or_default();
    args.iter()
        .filter(|a| !a.starts_with("--"))
        .map(|a| {
            let a = a.strip_prefix("file://").unwrap_or(a);
            let p = std::path::Path::new(a);
            if p.is_absolute() { p.to_path_buf() } else { cwd.join(p) }.display().to_string()
        })
        .collect()
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // --shot: niri's screenshot tool first; the picture taken then opens like --clipboard (nothing taken: nothing opens)
    if args.iter().any(|a| a == "--shot") {
        if !files::take_screenshot() {
            return;
        }
        args.retain(|a| a != "--shot");
        args.push("--clipboard".into());
    }
    match args.first().map(String::as_str) {
        Some("-V" | "--version") => {
            println!("fili-preview {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("-h" | "--help") => {
            println!(
                "fili-preview {}: Épreuve, the document and image viewer of Filigrane\n\n{USAGE}",
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        Some("--reduce") => {
            match reduce::command(&args[1..]) {
                Ok(line) => println!("{line}"),
                Err(e) => {
                    eprintln!("fili-preview: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        Some("ctl") => {
            match ctl::client(&args[1..]) {
                Ok(answer) => println!("{answer}"),
                Err(e) => {
                    eprintln!("fili-preview ctl: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        _ => {}
    }
    // print: the Print panel for one file, in the open window or in a new one started for it
    if args.first().is_some_and(|a| a == "print") {
        let job = match printing::job_from_args(&args[1..]) {
            Ok(j) => j,
            Err(e) => {
                eprintln!("fili-preview print: {e}");
                std::process::exit(2);
            }
        };
        if let Some(pid) = ctl::windows().first().copied() {
            // Handed when the window took it (a panel already open there: this job gets its own window)
            if ctl::client(&["--pid".into(), pid.to_string(), "print".into(), job.to_string()])
                .is_ok_and(|a| a.contains("\"ok\":true"))
            {
                window::focus_pid(pid);
                return;
            }
        }
        hand_over("FILI_PREVIEW_PRINT_JOB", &job.to_string());
    }
    // One window: a second launch hands its files to the open one and brings it to the front (--new-window: a tab moved out
    // of the window becomes its own window)
    if let Some(pid) = ctl::windows().first().copied().filter(|_| !args.iter().any(|a| a == "--new-window" || a == "print")) {
        let mut handed = true;
        for f in files_of(&args) {
            handed &= ctl::client(&["--pid".into(), pid.to_string(), "open".into(), f]).is_ok();
        }
        if args.iter().any(|a| a == "--clipboard") {
            handed &= ctl::client(&["--pid".into(), pid.to_string(), "action".into(), "paste-new".into()]).is_ok();
        }
        if handed {
            window::focus_pid(pid);
            return;
        }
    }
    // The log of the window (Debug panel, View > Debug Logs): ~/.local/state/filigrane/logs/fili-preview.log, panics and
    // QML errors become incidents (fili-incident)
    // Without a platform theme, Qt draws its own file dialog; through the portal, Open… shows the desktop's file chooser
    // (Casier on Filigrane). Must be set before the application object exists.
    if std::env::var_os("QT_QPA_PLATFORMTHEME").is_none() {
        hand_over("QT_QPA_PLATFORMTHEME", "xdgdesktopportal");
    }
    logs::init("fili-preview", "filigrane-os/fili-preview", env!("CARGO_PKG_VERSION"), theme::incidents_on());
    logs::capture_qt();
    let mut app = QGuiApplication::new();
    // Wayland app-id (niri rules, fili-preview.desktop)
    QGuiApplication::set_desktop_file_name(&QString::from("fili-preview"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // Development (`make run`): the QML is read from the source folders instead of the binary, so a change of a .qml file
        // needs no build. FILI_QML_DIR holds Main.qml; FILI_UI_QML the kit's folder, searched before the compiled-in Fili.UI.
        if let Ok(dir) = std::env::var("FILI_UI_QML") {
            engine.as_mut().add_import_path(&QString::from(&dir));
        }
        match std::env::var("FILI_QML_DIR") {
            Ok(dir) => engine.load(&QUrl::from(&format!("file://{dir}/Main.qml"))),
            Err(_) => engine.load(&QUrl::from("qrc:/qt/qml/Fili/Epreuve/qml/Main.qml")),
        }
    }
    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}
/// Sets a variable of the environment for the window (and Qt) to read.
#[allow(unsafe_code)]
fn hand_over(key: &str, value: &str) {
    // SAFETY: called from main before Qt starts, while the process has a single thread: nothing reads the environment
    // at the same time
    unsafe { std::env::set_var(key, value) };
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs};

    fn read(rel: &str) -> String {
        fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    // A misspelled token does not fail at run time: the item just stays transparent
    #[test]
    fn every_theme_token_used_in_qml_is_defined() {
        let defined: Vec<String> = fs::read_to_string(env!("FILI_UI_THEME_QML"))
            .unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix("readonly property "))
            .filter_map(|l| Some(l.split(':').next()?.split_whitespace().last()?.to_string()))
            .chain(["alpha".to_string()])
            .collect();
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|n| n == "FiliTheme.qml") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for (i, _) in text.match_indices("FiliTheme.") {
                let name: String = text[i + 10..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                assert!(defined.contains(&name), "{}: FiliTheme.{name} is not defined", path.display());
            }
        }
    }

    // A function the QML calls on Fili or cas but that is not exposed (#[qinvokable]) is a run-time TypeError that no
    // other test sees: the button just does nothing
    #[test]
    fn every_function_called_by_the_qml_is_exposed() {
        let bridge = read("src/bridge.rs");
        let lines: Vec<&str> = bridge.lines().map(str::trim).collect();
        // name used from QML -> exposed or not, for every `fn` declared in the bridge's extern block
        let mut exposed: HashMap<String, bool> = HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            // Declarations of the extern block end with ";" (the functions of the impl blocks end with "{")
            let Some(rest) = l.strip_prefix("fn ").filter(|_| l.ends_with(';')) else { continue };
            let rust_name = rest.split('(').next().unwrap_or("");
            let mut attrs = Vec::new();
            let mut j = i;
            while j > 0 && lines[j - 1].starts_with("#[") {
                j -= 1;
                attrs.push(lines[j]);
            }
            let cxx = attrs.iter().find_map(|a| a.strip_prefix("#[cxx_name = \"").and_then(|r| r.strip_suffix("\"]")));
            let camel = {
                let mut out = String::new();
                let mut up = false;
                for c in rust_name.chars() {
                    if c == '_' {
                        up = true;
                    } else if up {
                        out.extend(c.to_uppercase());
                        up = false;
                    } else {
                        out.push(c);
                    }
                }
                out
            };
            let ok = attrs.iter().any(|a| *a == "#[qinvokable]" || a.starts_with("#[qsignal"));
            exposed.insert(cxx.map_or(camel, String::from), ok);
        }
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            for obj in ["Fili.", "doc."] {
                for (i, _) in text.match_indices(obj) {
                    let name: String = text[i + obj.len()..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if text[i + obj.len() + name.len()..].starts_with('(')
                        && let Some(false) = exposed.get(&name)
                    {
                        panic!("{}: {obj}{name}() is called but not exposed to QML (missing #[qinvokable])", path.display());
                    }
                }
            }
        }
    }

    // A singleton that is not registered in build.rs is "not defined" at run time, which no other test would notice
    #[test]
    fn every_qml_singleton_is_registered() {
        let build = read("build.rs");
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            if fs::read_to_string(&path).unwrap().contains("pragma Singleton") {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                assert!(
                    build.contains(&format!("\"qml/{name}\").singleton(true)")),
                    "{name} is not registered as a singleton in build.rs"
                );
            }
        }
    }

    // A QML file that build.rs does not list is "type not found" at run time
    #[test]
    fn every_qml_file_is_listed_in_build_rs() {
        let build = read("build.rs");
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(build.contains(&format!("\"qml/{name}\"")), "{name} is not listed in build.rs");
        }
    }
}
