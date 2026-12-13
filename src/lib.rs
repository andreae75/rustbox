//! Rustbox: la parte comune dei programmi della raccolta. Ogni programma tiene il suo
//! nucleo (quello che fa) e usa questa libreria per il contorno.
//!
//! - [`impostazioni`]: i file `.ini` dei programmi e quello comune, che scrive Plancia;
//! - [`Lingua`] e [`lingua`]: la lingua dell'interfaccia, scelta in Plancia o presa dal sistema;
//! - [`plancia`]: apre Plancia alla pagina di un programma (l'icona delle impostazioni);
//! - `unica` (Windows): «solo una copia aperta»;
//! - `finestra` (Windows): l'icona della finestra;
//! - `mac` (macOS): la barra dei menu nelle sei lingue, le viste che AppKit non ha già
//!   pronte, i pulsanti con le icone SF Symbols, il Finder e le altre app.

use std::sync::OnceLock;

#[cfg(windows)]
pub mod finestra;
pub mod impostazioni;
#[cfg(target_os = "macos")]
pub mod mac;
pub mod plancia;
#[cfg(windows)]
pub mod unica;

/// Le lingue dell'interfaccia di Rustbox. Le altre diventano l'inglese.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lingua {
    It,
    En,
    De,
    Es,
    Fr,
    Pt,
}

/// Le sei, nell'ordine delle tabelle dei testi.
pub const TUTTE: [Lingua; 6] = [
    Lingua::It,
    Lingua::En,
    Lingua::De,
    Lingua::Es,
    Lingua::Fr,
    Lingua::Pt,
];

impl Lingua {
    /// Da un codice come `it`, `it-IT` o `pt_PT`; `None` se non è una delle sei.
    pub fn da_codice(codice: &str) -> Option<Self> {
        match codice.get(..2)?.to_ascii_lowercase().as_str() {
            "it" => Some(Lingua::It),
            "en" => Some(Lingua::En),
            "de" => Some(Lingua::De),
            "es" => Some(Lingua::Es),
            "fr" => Some(Lingua::Fr),
            "pt" => Some(Lingua::Pt),
            _ => None,
        }
    }

    /// La prima delle sei tra quelle chieste, in ordine; altrimenti l'inglese.
    pub fn scegli<S: AsRef<str>>(preferite: &[S]) -> Self {
        preferite
            .iter()
            .find_map(|c| Self::da_codice(c.as_ref()))
            .unwrap_or(Lingua::En)
    }

    pub fn codice(self) -> &'static str {
        match self {
            Lingua::It => "it",
            Lingua::En => "en",
            Lingua::De => "de",
            Lingua::Es => "es",
            Lingua::Fr => "fr",
            Lingua::Pt => "pt",
        }
    }

    /// Il nome della lingua nella lingua stessa: così si riconosce in ogni interfaccia.
    pub fn nome(self) -> &'static str {
        match self {
            Lingua::It => "Italiano",
            Lingua::En => "English",
            Lingua::De => "Deutsch",
            Lingua::Es => "Español",
            Lingua::Fr => "Français",
            Lingua::Pt => "Português",
        }
    }
}

/// La lingua dei programmi, scelta una volta all'avvio: la variabile `RUSTBOX_LINGUA`
/// (per provare), poi quella comune di Plancia, poi quelle del sistema; se nessuna è
/// una delle sei, l'inglese.
pub fn lingua() -> Lingua {
    static LINGUA: OnceLock<Lingua> = OnceLock::new();
    *LINGUA.get_or_init(|| {
        #[cfg(target_os = "macos")]
        return mac::lingua_del_mac("RUSTBOX_LINGUA");
        #[cfg(not(target_os = "macos"))]
        {
            let mut preferite: Vec<String> = std::env::var("RUSTBOX_LINGUA").into_iter().collect();
            preferite.extend(impostazioni::lingua_comune().map(|l| l.codice().to_string()));
            // Su Windows prima la lingua regionale: Windows può essere in inglese con i
            // formati regionali in italiano.
            #[cfg(windows)]
            {
                let mut nome = [0u16; 85];
                let n =
                    unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut nome) };
                if n > 1 {
                    preferite.push(String::from_utf16_lossy(&nome[..n as usize - 1]));
                }
            }
            preferite.extend(sys_locale::get_locales());
            Lingua::scegli(&preferite)
        }
    })
}

#[cfg(test)]
mod prove {
    use super::Lingua;

    #[test]
    fn sceglie_la_prima_conosciuta() {
        assert_eq!(Lingua::scegli(&["ja-JP", "de-CH", "it"]), Lingua::De);
        assert_eq!(Lingua::scegli(&["ja"]), Lingua::En);
        assert_eq!(Lingua::scegli::<&str>(&[]), Lingua::En);
        assert_eq!(Lingua::da_codice("pt_PT"), Some(Lingua::Pt));
    }
}
