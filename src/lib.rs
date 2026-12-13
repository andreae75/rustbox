//! Rustbox: la parte comune dei programmi della raccolta.
//!
//! Per ora c'è quello che serve alle finestre native del Mac (`mac`): la barra dei menu con
//! le voci di sistema nelle sei lingue, le viste che AppKit non ha già pronte, i pulsanti
//! con le icone SF Symbols, il Finder e le altre app. Ogni programma tiene il suo nucleo
//! (quello che fa) e usa questa libreria per il contorno.

pub mod impostazioni;
#[cfg(target_os = "macos")]
pub mod mac;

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
