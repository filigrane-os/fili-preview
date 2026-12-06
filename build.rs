// QML interface compiled into the binary (module Fili.Epreuve, qrc:/qt/qml/Fili/Epreuve/qml/), Rust objects of src/bridge.rs,
// and the C shim over MuPDF (src/doc/mupdf_shim.c) linked with the static MuPDF of the system (mupdf-devel on Void).
use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    // Tokens of the shared kit (Fili.UI), for the test that checks the FiliTheme.* names used in the QML
    if let Ok(p) = std::env::var("DEP_FILI_UI_THEME_QML") {
        println!("cargo::rustc-env=FILI_UI_THEME_QML={p}");
    }
    // Version of the About card: tag or commit of the repository (absent outside a repository)
    if let Ok(o) = std::process::Command::new("git").args(["describe", "--tags", "--always", "--dirty"]).output()
        && o.status.success()
    {
        println!("cargo:rustc-env=FILI_PREVIEW_GIT={}", String::from_utf8_lossy(&o.stdout).trim());
    }
    mupdf();
    CxxQtBuilder::new_qml_module(
        QmlModule::new("Fili.Epreuve")
            .qml_files([
                "qml/Main.qml",
                "qml/PrintPanel.qml",
                "qml/TabView.qml",
                "qml/DocView.qml",
                "qml/ImageView.qml",
                "qml/TextView.qml",
                "qml/MarkupBar.qml",
                "qml/PageMarkup.qml",
                "qml/ImageMarkup.qml",
                "qml/TextPlacer.qml",
                "qml/CompareView.qml",
                "qml/TableDocView.qml",
                "qml/FontView.qml",
                "qml/LightTable.qml",
            ])
            .depend("Fili.UI")
            .depend("QtQuick")
            .depend("QtQuick.Controls"),
    )
    // Fonts of the interface travel with the binary: the application looks the same on any distribution
    .qrc_resources([
        "fonts/Jost-Variable.ttf",
        "fonts/JetBrainsMono-Variable.ttf",
        "fonts/FiliIcons.ttf",
        "icons/fili-preview.svg",
    ])
    .qt_module("Quick")
    .files(["src/bridge.rs"])
    .build();
}

// MuPDF reports its errors with longjmp (fz_try / fz_catch), which Rust cannot cross: every call goes through the C shim, which
// catches them. MUPDF_DIR (a prefix with include/ and lib/) overrides the system copy.
fn mupdf() {
    let prefix = std::env::var("MUPDF_DIR").unwrap_or_else(|_| "/usr".into());
    println!("cargo:rerun-if-env-changed=MUPDF_DIR");
    println!("cargo:rerun-if-changed=src/doc/mupdf_shim.c");
    cc::Build::new().file("src/doc/mupdf_shim.c").include(format!("{prefix}/include")).warnings(true).compile("epreuve_mupdf");
    println!("cargo:rustc-link-search=native={prefix}/lib");
    println!("cargo:rustc-link-lib=static=mupdf");
    println!("cargo:rustc-link-lib=static=mupdf-third");
    for lib in ["jpeg", "openjp2", "jbig2dec", "m"] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
