//! Il Finder, il browser e le altre app di Rustbox.

use std::path::{Path, PathBuf};
use std::process::Command;

use objc2_app_kit::{NSOpenPanel, NSWorkspace};
use objc2_foundation::{MainThreadMarker, NSURL};

use super::comuni::ns;

/// Mostra nel Finder: una cartella si apre, un file si seleziona nella sua cartella.
pub fn mostra_nel_finder(percorso: &Path) {
    let mut c = Command::new("open");
    if !percorso.is_dir() {
        c.arg("-R");
    }
    let _ = c.arg(percorso).spawn();
}

/// Apre con il programma predefinito per quel tipo di file.
pub fn apri(percorso: &Path) {
    let _ = Command::new("open").arg(percorso).spawn();
}

/// Apre un file di testo (un log) con l'editor di testo predefinito.
pub fn apri_come_testo(percorso: &Path) {
    let _ = Command::new("open").arg("-t").arg(percorso).spawn();
}

/// Apre un indirizzo nel browser.
pub fn apri_indirizzo(indirizzo: &str) {
    if let Some(url) = NSURL::URLWithString(&ns(indirizzo)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

/// Un'altra app di Rustbox: accanto a questa (nella stessa cartella, di solito
/// `~/Applications/Rustbox`), o in `~/Applications/Rustbox` e `/Applications`.
pub fn app_di_rustbox(nome: &str) -> Option<PathBuf> {
    let file = format!("{nome}.app");
    let accanto = std::env::current_exe()
        .ok()
        .and_then(|e| Some(e.ancestors().nth(4)?.join(&file)));
    let casa = std::env::var_os("HOME").map(|h| Path::new(&h).join("Applications/Rustbox").join(&file));
    [accanto, casa, Some(Path::new("/Applications").join(&file))]
        .into_iter()
        .flatten()
        .find(|p| p.is_dir())
}

/// Apre `percorso` con un'app precisa.
pub fn apri_con(app: &Path, percorso: &Path) {
    let _ = Command::new("open").arg("-a").arg(app).arg(percorso).spawn();
}

/// La finestra di scelta di una cartella; `None` se si annulla.
pub fn scegli_cartella(mtm: MainThreadMarker, messaggio: &str) -> Option<PathBuf> {
    let p = NSOpenPanel::openPanel(mtm);
    p.setCanChooseDirectories(true);
    p.setCanChooseFiles(false);
    p.setCanCreateDirectories(true);
    p.setAllowsMultipleSelection(false);
    p.setMessage(Some(&ns(messaggio)));
    if p.runModal() != objc2_app_kit::NSModalResponseOK {
        return None;
    }
    p.URL()?.path().map(|s| PathBuf::from(s.to_string()))
}

/// La finestra di scelta di un file con una di queste estensioni (vuoto = tutte).
pub fn scegli_file(mtm: MainThreadMarker, messaggio: &str, estensioni: &[&str]) -> Option<PathBuf> {
    let p = NSOpenPanel::openPanel(mtm);
    p.setCanChooseDirectories(false);
    p.setAllowsMultipleSelection(false);
    p.setMessage(Some(&ns(messaggio)));
    if !estensioni.is_empty() {
        let tipi: Vec<_> = estensioni.iter().map(|e| ns(e)).collect();
        #[allow(deprecated)]
        p.setAllowedFileTypes(Some(&objc2_foundation::NSArray::from_retained_slice(&tipi)));
    }
    if p.runModal() != objc2_app_kit::NSModalResponseOK {
        return None;
    }
    p.URL()?.path().map(|s| PathBuf::from(s.to_string()))
}

/// Apre (o porta davanti, se è già aperta) un'altra app di Rustbox; `false` se non si trova.
pub fn apri_app_di_rustbox(nome: &str) -> bool {
    match app_di_rustbox(nome) {
        Some(app) => Command::new("open").arg("-a").arg(app).spawn().is_ok(),
        None => false,
    }
}

/// Se un'app con questo identificativo (`io.github.andreae75.rustabile`) è aperta adesso.
pub fn app_aperta(id: &str) -> bool {
    NSWorkspace::sharedWorkspace()
        .runningApplications()
        .iter()
        .any(|a| a.bundleIdentifier().is_some_and(|b| b.to_string() == id))
}
