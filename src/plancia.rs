//! L'icona delle impostazioni di ogni programma apre Plancia, che sta nella stessa
//! cartella (per esempio `C:\Bin\Rustbox`), alla pagina del programma.

use std::path::PathBuf;
use std::process::Command;

fn eseguibile() -> Option<PathBuf> {
    let nome = if cfg!(windows) {
        "Plancia.exe"
    } else {
        "plancia"
    };
    let accanto = std::env::current_exe().ok()?.parent()?.join(nome);
    accanto.is_file().then_some(accanto)
}

/// Apre Plancia alla pagina di `programma` (la cartella delle sue impostazioni, per esempio `retino`).
/// Restituisce `false` se Plancia non c'è o non parte.
pub fn apri(programma: &str) -> bool {
    eseguibile().is_some_and(|plancia| {
        Command::new(plancia)
            .args(["--pagina", programma])
            .spawn()
            .is_ok()
    })
}

/// La pagina chiesta con `--pagina`, per Plancia.
pub fn pagina_chiesta() -> Option<String> {
    let mut argomenti = std::env::args().skip(1);
    while let Some(a) = argomenti.next() {
        if a == "--pagina" {
            return argomenti.next();
        }
    }
    None
}
