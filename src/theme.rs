// Theme and window settings of the window. The theme is read by the kit (fili_ui::theme): ~/.config/filigrane/fili-preview.toml over the
// shared theme.toml over the theme in use ([theme] base) over the reference.
use fili_ui::theme as kit;
use std::env;
use std::path::PathBuf;

const APP: &str = "fili-preview";

pub fn path() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    let dir = env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    PathBuf::from(dir).join("filigrane/fili-preview.toml")
}

// `[window] header = false` / `footer = false` (written by `fili-theme header|footer off`) in fili-file.toml, which takes
// precedence, or in the shared ~/.config/filigrane/theme.toml; the command-line flags --no-header / --header and
// --no-footer / --footer win over both. Absent or invalid: the part is shown.
#[cfg(test)]
pub fn window_layers(key: &str, global: &str, user: &str, args: &[String]) -> bool {
    kit::window_layers(key, global, user, args)
}

// Incidents (src/logs.rs): a crash or a QML error is recorded and reported to the user, unless `[debug] incidents = "off"`
pub fn incidents_on() -> bool {
    kit::setting(APP, "debug", "incidents").as_deref() != Some("off")
}

pub fn window_part(key: &str, args: &[String]) -> bool {
    kit::window_part(APP, key, args)
}

/// A plain setting of fili-preview.toml (`[view] zoom = "fit-width"`), None when absent
pub fn setting(section: &str, key: &str) -> Option<String> {
    kit::setting(APP, section, key)
}

/// What "Settings…" writes when the file does not exist yet: every real setting, commented out at its default
pub const SETTINGS_TEMPLATE: &str =
    "# Épreuve (fili-preview) settings. Uncomment a line to change it; the window follows the file live.
# Theme keys ([theme], [theme.dark], [theme.light], [window]) work here too, over ~/.config/filigrane/theme.toml.

[view]
# Zoom of a document when it opens: \"fit-width\", \"fit-page\" or \"actual\" (100 %)
# zoom = \"fit-width\"
# Pages one after the other (\"continuous\"), one at a time (\"single\") or two side by side (\"two\")
# layout = \"continuous\"
# The sidebar (thumbnails, contents) open when a document opens
# sidebar = true

[markup]
# Colour of the highlighter and of the shapes
# color = \"#d2bf92\"
# Folder of the annotated screenshots saved with Ctrl+S (default: the screenshot folder of niri, else ~/Pictures/Screenshots)
# screenshots = \"~/Pictures/Screenshots\"

[debug]
# A crash or an error of the interface becomes an incident (notification, then Lia); \"off\" to turn it off
# incidents = \"on\"
";

// Theme merged by the kit's reader: the application's file over theme.toml over the theme in use ([theme] base)
// over the reference, as JSON
pub fn theme_json() -> String {
    kit::theme_json(Some(APP))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_parts_follow_flag_then_app_then_global() {
        let none: Vec<String> = Vec::new();
        assert!(window_layers("header", "", "", &none), "shown by default");
        assert!(!window_layers("header", "[window]\nheader = false\n", "", &none), "shared file");
        assert!(
            window_layers("header", "[window]\nheader = false\n", "[window]\nheader = true\n", &none),
            "the app wins over the shared file"
        );
        assert!(!window_layers("footer", "", "[window]\nfooter = false\n", &none));
        let off = vec!["--no-header".to_string()];
        assert!(!window_layers("header", "", "[window]\nheader = true\n", &off), "the flag wins over both");
        let on = vec!["--no-header".to_string(), "--header".to_string()];
        assert!(window_layers("header", "[window]\nheader = false\n", "", &on), "the last flag counts");
        assert!(window_layers("header", "[window]\nheader = maybe\n", "", &none), "an invalid value is ignored");
    }

}
