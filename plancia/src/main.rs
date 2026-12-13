//! Plancia: le impostazioni di tutta Rustbox in una finestra, un programma per pagina.
//! I programmi la aprono con l'icona delle impostazioni (`rustbox::plancia::apri`).

// Nella versione finale niente finestra nera del terminale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod finestra;
#[cfg(windows)]
mod testi;

#[cfg(windows)]
fn main() {
    finestra::avvia();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Questa è la finestra per Windows.");
}
