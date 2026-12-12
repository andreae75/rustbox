//! La barra dei menu. `Barra::nuova` mette il menu dell'app (Informazioni, Impostazioni
//! se servono, Nascondi, Esci); il programma aggiunge i suoi con `menu`, poi
//! `composizione` e `finestra` danno i due menu standard, e `installa` la attiva.
//!
//! Le voci senza destinatario seguono la catena dei responder: la vista attiva,
//! la finestra, l'applicazione e il suo delegato. Così ⌘C copia dalla vista che ha
//! il fuoco e i comandi del programma arrivano al suo delegato.

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::MainThreadMarker;

use super::comuni::ns;
use super::testi::{Sistema, testo_di_sistema};
use crate::Lingua;

/// Una voce: testo, comando, tasto e modificatori (⌘ se non si dice altro).
pub struct Voce {
    pub testo: String,
    pub azione: Option<Sel>,
    pub tasto: String,
    pub modificatori: NSEventModifierFlags,
    pub etichetta: isize,
}

impl Voce {
    pub fn new(testo: impl Into<String>, azione: Sel, tasto: &str) -> Self {
        Voce {
            testo: testo.into(),
            azione: Some(azione),
            tasto: tasto.into(),
            modificatori: NSEventModifierFlags::Command,
            etichetta: 0,
        }
    }

    /// Altri modificatori oltre a ⌘ (es. `Control` per ⌃⌘F).
    pub fn con(mut self, piu: NSEventModifierFlags) -> Self {
        self.modificatori |= piu;
        self
    }

    /// Un numero che il comando ritrova con `tag()` (es. quale voce di un elenco).
    pub fn etichetta(mut self, n: isize) -> Self {
        self.etichetta = n;
        self
    }

    pub fn separatore() -> Self {
        Voce {
            testo: String::new(),
            azione: None,
            tasto: String::new(),
            modificatori: NSEventModifierFlags::empty(),
            etichetta: -1,
        }
    }

    fn crea(&self, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
        if self.azione.is_none() && self.etichetta == -1 {
            return NSMenuItem::separatorItem(mtm);
        }
        let v = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &ns(&self.testo),
                self.azione,
                &ns(&self.tasto),
            )
        };
        v.setKeyEquivalentModifierMask(self.modificatori);
        v.setTag(self.etichetta);
        v
    }
}

pub struct Barra {
    mtm: MainThreadMarker,
    barra: Retained<NSMenu>,
    finestre: Option<Retained<NSMenu>>,
    lingua: Lingua,
    app: String,
}

impl Barra {
    /// Con il menu dell'app. `impostazioni`: il comando di «Impostazioni…» (⌘,), se c'è.
    pub fn nuova(mtm: MainThreadMarker, app: &str, lingua: Lingua, impostazioni: Option<Sel>) -> Self {
        let mut b = Barra {
            mtm,
            barra: NSMenu::new(mtm),
            finestre: None,
            lingua,
            app: app.into(),
        };
        let mut voci = vec![
            Voce::new(b.t(Sistema::Informazioni), sel!(orderFrontStandardAboutPanel:), ""),
            Voce::separatore(),
        ];
        if let Some(azione) = impostazioni {
            voci.push(Voce::new(b.t(Sistema::Impostazioni), azione, ","));
            voci.push(Voce::separatore());
        }
        voci.extend([
            Voce::new(b.t(Sistema::Nascondi), sel!(hide:), "h"),
            Voce::new(b.t(Sistema::NascondiAltre), sel!(hideOtherApplications:), "h")
                .con(NSEventModifierFlags::Option),
            Voce::new(b.t(Sistema::MostraTutte), sel!(unhideAllApplications:), ""),
            Voce::separatore(),
            Voce::new(b.t(Sistema::Esci), sel!(terminate:), "q"),
        ]);
        let nome = b.app.clone();
        b.aggiungi(&nome, &voci);
        b
    }

    /// Un testo di sistema nella lingua della barra (per le voci che il programma compone).
    pub fn t(&self, testo: Sistema) -> String {
        testo_di_sistema(testo, self.lingua, &self.app)
    }

    fn aggiungi(&mut self, titolo: &str, voci: &[Voce]) -> Retained<NSMenu> {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(self.mtm), &ns(titolo));
        for v in voci {
            menu.addItem(&v.crea(self.mtm));
        }
        let cima = NSMenuItem::new(self.mtm);
        cima.setSubmenu(Some(&menu));
        self.barra.addItem(&cima);
        menu
    }

    /// Un menu del programma.
    pub fn menu(mut self, titolo: &str, voci: Vec<Voce>) -> Self {
        self.aggiungi(titolo, &voci);
        self
    }

    /// Archivio con le voci del programma e, in fondo, Chiudi (⌘W).
    pub fn archivio(mut self, mut voci: Vec<Voce>) -> Self {
        if !voci.is_empty() {
            voci.push(Voce::separatore());
        }
        voci.push(Voce::new(self.t(Sistema::Chiudi), sel!(performClose:), "w"));
        let titolo = self.t(Sistema::Archivio);
        self.aggiungi(&titolo, &voci);
        self
    }

    /// Composizione: annulla, taglia, copia, incolla, seleziona tutto. Senza questo
    /// menu ⌘C e ⌘V non funzionano nemmeno nei campi di testo.
    pub fn composizione(mut self) -> Self {
        let voci = vec![
            Voce::new(self.t(Sistema::Annulla), sel!(undo:), "z"),
            Voce::new(self.t(Sistema::Ripeti), sel!(redo:), "z").con(NSEventModifierFlags::Shift),
            Voce::separatore(),
            Voce::new(self.t(Sistema::Taglia), sel!(cut:), "x"),
            Voce::new(self.t(Sistema::Copia), sel!(copy:), "c"),
            Voce::new(self.t(Sistema::Incolla), sel!(paste:), "v"),
            Voce::new(self.t(Sistema::SelezionaTutto), sel!(selectAll:), "a"),
        ];
        let titolo = self.t(Sistema::Composizione);
        self.aggiungi(&titolo, &voci);
        self
    }

    /// Vista con le voci del programma e, in fondo, lo schermo intero (⌃⌘F).
    pub fn vista(mut self, mut voci: Vec<Voce>) -> Self {
        if !voci.is_empty() {
            voci.push(Voce::separatore());
        }
        voci.push(
            Voce::new(self.t(Sistema::SchermoIntero), sel!(toggleFullScreen:), "f")
                .con(NSEventModifierFlags::Control),
        );
        let titolo = self.t(Sistema::Vista);
        self.aggiungi(&titolo, &voci);
        self
    }

    /// Finestra: contrai, zoom, porta davanti; macOS ci aggiunge l'elenco delle finestre.
    pub fn finestra(mut self) -> Self {
        let voci = vec![
            Voce::new(self.t(Sistema::Contrai), sel!(performMiniaturize:), "m"),
            Voce::new(self.t(Sistema::Zoom), sel!(performZoom:), ""),
            Voce::separatore(),
            Voce::new(self.t(Sistema::PortaDavanti), sel!(arrangeInFront:), ""),
        ];
        let titolo = self.t(Sistema::Finestra);
        self.finestre = Some(self.aggiungi(&titolo, &voci));
        self
    }

    pub fn installa(self, app: &NSApplication) {
        app.setMainMenu(Some(&self.barra));
        if let Some(f) = &self.finestre {
            app.setWindowsMenu(Some(f));
        }
    }
}
