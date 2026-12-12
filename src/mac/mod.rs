//! Il contorno delle finestre native del Mac (AppKit, con le crate objc2).
//!
//! - [`Barra`]: la barra dei menu, con il menu dell'app, Composizione e Finestra già pronti
//!   nelle sei lingue; il programma aggiunge i suoi.
//! - [`Ribaltata`], [`Riquadro`], [`Bersaglio`]: una vista che conta dall'alto (per i
//!   contenuti che scorrono), una scheda con lo sfondo arrotondato, una vista che riceve
//!   i file trascinati.
//! - funzioni per etichette, pulsanti con icone, pile, vincoli, il Finder e le altre app.

mod comuni;
mod menu;
mod sistema;
mod testi;
mod viste;

pub use comuni::*;
pub use menu::{Barra, Voce};
pub use sistema::*;
pub use testi::{Sistema, testo_di_sistema};
pub use viste::{Bersaglio, Ribaltata, Riquadro};
