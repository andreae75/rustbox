//! I file delle impostazioni dei programmi di Rustbox: `impostazioni.ini` nella cartella
//! di configurazione del programma, con un gruppo come `[Rustabile]` e righe `chiave=valore`
//! (il formato del `KeyFile` di GLib).
//!
//! - Mac: `~/Library/Application Support/<programma>/`
//! - Linux: `~/.config/<programma>/` (o `$XDG_CONFIG_HOME`)
//! - Windows: `%APPDATA%\<programma>\`
//!
//! [`Ini`] cambia solo le voci che gli si chiede: le altre righe, i commenti e gli altri
//! gruppi restano com'erano. Così il pannello di controllo può scrivere nel file di un
//! programma senza sapere tutto quello che il programma ci tiene.

use std::io;
use std::path::{Path, PathBuf};

/// La cartella di configurazione del sistema (quella di `dirs::config_dir`).
pub fn cartella_di_configurazione() -> Option<PathBuf> {
    let casa = || std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(target_os = "macos") {
        casa().map(|c| c.join("Library/Application Support"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| casa().map(|c| c.join(".config")))
    }
}

/// Il file delle impostazioni di un programma: `<configurazione>/<cartella>/impostazioni.ini`.
pub fn file_di(cartella: &str) -> PathBuf {
    cartella_di_configurazione()
        .unwrap_or_default()
        .join(cartella)
        .join("impostazioni.ini")
}

/// Le impostazioni comuni a tutti i programmi: `rustbox/impostazioni.ini`, gruppo `[Rustbox]`.
pub fn comuni() -> Ini {
    Ini::di("rustbox", "Rustbox")
}

/// La lingua scelta per tutta la raccolta (nella Plancia); `None` se è `auto` o manca,
/// e allora vale quella del sistema.
pub fn lingua_comune() -> Option<crate::Lingua> {
    comuni().leggi("lingua").and_then(crate::Lingua::da_codice)
}

/// «Solo una copia aperta» per un programma: la sua scelta (`true`/`false` nel suo file),
/// o, se manca o è `generale`, quella comune, che di base è sì.
pub fn una_copia(programma: &Ini) -> bool {
    programma.sì_o_no("una_copia", comuni().sì_o_no("una_copia", true))
}

/// Un file `.ini` aperto su un gruppo.
pub struct Ini {
    percorso: PathBuf,
    gruppo: String,
    righe: Vec<String>,
}

impl Ini {
    /// Il file di un programma (`cartella` come `rustabile`) sul gruppo `gruppo` (come `Rustabile`).
    /// Se il file non c'è ancora, è vuoto: si crea al primo `salva`.
    pub fn di(cartella: &str, gruppo: &str) -> Self {
        Self::da_file(file_di(cartella), gruppo)
    }

    pub fn da_file(percorso: impl Into<PathBuf>, gruppo: &str) -> Self {
        let percorso = percorso.into();
        let testo = std::fs::read_to_string(&percorso).unwrap_or_default();
        Ini {
            percorso,
            gruppo: gruppo.into(),
            righe: testo.lines().map(String::from).collect(),
        }
    }

    pub fn percorso(&self) -> &Path {
        &self.percorso
    }

    /// Le righe del gruppo: dalla riga dopo `[Gruppo]` fino al gruppo seguente.
    fn gruppo(&self) -> Option<std::ops::Range<usize>> {
        let intestazione = format!("[{}]", self.gruppo);
        let inizio = self.righe.iter().position(|r| r.trim() == intestazione)? + 1;
        let fine = self.righe[inizio..]
            .iter()
            .position(|r| r.trim_start().starts_with('['))
            .map_or(self.righe.len(), |n| inizio + n);
        Some(inizio..fine)
    }

    /// Dove sta `chiave` nel gruppo.
    fn riga_di(&self, chiave: &str) -> Option<usize> {
        self.gruppo()?.find(|&i| {
            let r = self.righe[i].trim_start();
            !r.starts_with(['#', ';']) && r.split_once('=').is_some_and(|(k, _)| k.trim() == chiave)
        })
    }

    /// Il valore di `chiave`, senza spazi ai lati; `None` se non c'è.
    pub fn leggi(&self, chiave: &str) -> Option<&str> {
        let i = self.riga_di(chiave)?;
        self.righe[i].split_once('=').map(|(_, v)| v.trim())
    }

    /// `true`/`false` (anche `1`/`0`, `si`/`no`); `predefinito` se manca o non si capisce.
    pub fn sì_o_no(&self, chiave: &str, predefinito: bool) -> bool {
        match self.leggi(chiave).map(str::to_ascii_lowercase).as_deref() {
            Some("true" | "1" | "si" | "sì" | "yes") => true,
            Some("false" | "0" | "no") => false,
            _ => predefinito,
        }
    }

    /// Mette `chiave=valore` nel gruppo: al posto della riga che c'era, se c'era,
    /// altrimenti in fondo al gruppo (che nasce se manca).
    pub fn scrivi(&mut self, chiave: &str, valore: &str) {
        // Una riga sola: un a capo spezzerebbe il file.
        let valore: String = valore.chars().filter(|c| *c != '\n' && *c != '\r').collect();
        let riga = format!("{chiave}={valore}");
        if let Some(i) = self.riga_di(chiave) {
            self.righe[i] = riga;
            return;
        }
        match self.gruppo() {
            Some(g) => {
                // Dopo l'ultima riga piena del gruppo, prima delle righe vuote che lo chiudono.
                let mut dove = g.end;
                while dove > g.start && self.righe[dove - 1].trim().is_empty() {
                    dove -= 1;
                }
                self.righe.insert(dove, riga);
            }
            None => {
                if self.righe.last().is_some_and(|r| !r.trim().is_empty()) {
                    self.righe.push(String::new());
                }
                self.righe.push(format!("[{}]", self.gruppo));
                self.righe.push(riga);
            }
        }
    }

    pub fn scrivi_sì_o_no(&mut self, chiave: &str, valore: bool) {
        self.scrivi(chiave, if valore { "true" } else { "false" });
    }

    pub fn testo(&self) -> String {
        let mut t = self.righe.join("\n");
        t.push('\n');
        t
    }

    /// Scrive il file: prima in uno accanto, poi al suo posto, così non resta mai a metà.
    /// Su Mac e Linux il file è leggibile solo dal proprietario (può contenere cookie).
    pub fn salva(&self) -> io::Result<()> {
        if let Some(cartella) = self.percorso.parent() {
            std::fs::create_dir_all(cartella)?;
        }
        let provvisorio = self.percorso.with_extension("ini.nuovo");
        std::fs::write(&provvisorio, self.testo())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&provvisorio, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&provvisorio, &self.percorso)
    }
}

#[cfg(test)]
mod prove {
    use super::Ini;

    fn ini(testo: &str) -> Ini {
        let mut i = Ini::da_file("/non/esiste/impostazioni.ini", "Rustabile");
        i.righe = testo.lines().map(String::from).collect();
        i
    }

    #[test]
    fn legge_solo_nel_suo_gruppo() {
        let i = ini("volume=0.1\n[Altro]\nvolume=0.2\n[Rustabile]\n# volume=0.9\nvolume = 0.35 \ncasuale=true\n");
        assert_eq!(i.leggi("volume"), Some("0.35"));
        assert!(i.sì_o_no("casuale", false));
        assert!(i.sì_o_no("ripeti", true));
        assert_eq!(i.leggi("manca"), None);
    }

    #[test]
    fn cambia_una_riga_e_lascia_il_resto() {
        let mut i = ini("[Rustabile]\ntrascina_suona=true\nvolume=0.8\n\n[Altro]\nx=1\n");
        i.scrivi_sì_o_no("trascina_suona", false);
        i.scrivi("lingua", "de");
        assert_eq!(i.testo(), "[Rustabile]\ntrascina_suona=false\nvolume=0.8\nlingua=de\n\n[Altro]\nx=1\n");
    }

    #[test]
    fn crea_il_gruppo_se_manca() {
        let mut i = ini("");
        i.scrivi("cookie", "a=1\nb=2");
        assert_eq!(i.testo(), "[Rustabile]\ncookie=a=1b=2\n");
        assert_eq!(i.leggi("cookie"), Some("a=1b=2"));
    }

    #[test]
    fn salva_e_rilegge() {
        let cartella = std::env::temp_dir().join(format!("rustbox-prova-{}", std::process::id()));
        let file = cartella.join("impostazioni.ini");
        let mut i = Ini::da_file(&file, "Prova");
        i.scrivi("cartella", "/tmp/x y");
        i.salva().unwrap();
        assert_eq!(Ini::da_file(&file, "Prova").leggi("cartella"), Some("/tmp/x y"));
        let _ = std::fs::remove_dir_all(cartella);
    }
}
