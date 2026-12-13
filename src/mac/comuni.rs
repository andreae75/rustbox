//! Le piccole cose che ogni finestra usa: testi, icone, etichette, pulsanti, pile,
//! vincoli, il thread principale, l'avvio dell'applicazione.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSButton, NSColor,
    NSControlSize, NSFont, NSImage, NSLayoutConstraintOrientation, NSLineBreakMode, NSStackView,
    NSTextField, NSUserInterfaceLayoutOrientation, NSView,
};
use objc2_foundation::{MainThreadMarker, NSEdgeInsets, NSLocale, NSString, NSTimer};

use crate::Lingua;

pub fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

/// La lingua dell'interfaccia: la variabile `variabile` (es. `PORTOLANO_LINGUA=de`) se c'è,
/// poi la lingua comune di Rustbox (scelta nella Plancia), poi le lingue preferite del Mac.
pub fn lingua_del_mac(variabile: &str) -> Lingua {
    let mut preferite: Vec<String> = std::env::var(variabile).into_iter().collect();
    preferite.extend(crate::impostazioni::lingua_comune().map(|l| l.codice().to_string()));
    preferite.extend(NSLocale::preferredLanguages().iter().map(|l| l.to_string()));
    Lingua::scegli(&preferite)
}

/// Un'icona SF Symbols (`"folder"`, `"pause.fill"`…), con la descrizione per VoiceOver.
pub fn simbolo(nome: &str, descrizione: &str) -> Option<Retained<NSImage>> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns(nome), Some(&ns(descrizione)))
}

/// Un'etichetta su una riga, che si accorcia con «…» se non c'è posto.
pub fn etichetta(mtm: MainThreadMarker, testo: &str) -> Retained<NSTextField> {
    let e = NSTextField::labelWithString(&ns(testo), mtm);
    e.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    e.setContentCompressionResistancePriority_forOrientation(
        1.0,
        NSLayoutConstraintOrientation::Horizontal,
    );
    e
}

/// Un'etichetta che va a capo, larga al massimo `larga` punti.
pub fn etichetta_a_capo(mtm: MainThreadMarker, testo: &str, larga: f64) -> Retained<NSTextField> {
    let e = NSTextField::wrappingLabelWithString(&ns(testo), mtm);
    e.setPreferredMaxLayoutWidth(larga);
    e
}

pub fn grassetto(mtm: MainThreadMarker, testo: &str, misura: f64) -> Retained<NSTextField> {
    let e = etichetta(mtm, testo);
    e.setFont(Some(&NSFont::boldSystemFontOfSize(misura)));
    e
}

/// Piccola e grigia, per i dettagli.
pub fn nota(mtm: MainThreadMarker, testo: &str) -> Retained<NSTextField> {
    let e = etichetta(mtm, testo);
    e.setFont(Some(&NSFont::systemFontOfSize(NSFont::smallSystemFontSize())));
    e.setTextColor(Some(&NSColor::secondaryLabelColor()));
    e
}

/// Un pulsante con solo l'icona, senza bordo; `etichetta` arriva al comando con `tag()`.
pub fn pulsante_icona(
    mtm: MainThreadMarker,
    icona: &str,
    descrizione: &str,
    destinatario: Option<&AnyObject>,
    azione: Sel,
    etichetta: isize,
) -> Retained<NSButton> {
    let immagine = simbolo(icona, descrizione).unwrap_or_else(NSImage::new);
    let p = unsafe { NSButton::buttonWithImage_target_action(&immagine, destinatario, Some(azione), mtm) };
    p.setBordered(false);
    p.setToolTip(Some(&ns(descrizione)));
    p.setTag(etichetta);
    p.setContentHuggingPriority_forOrientation(750.0, NSLayoutConstraintOrientation::Horizontal);
    p
}

/// Un pulsante normale, con scritta e, se c'è, icona.
pub fn pulsante(
    mtm: MainThreadMarker,
    testo: &str,
    icona: Option<&str>,
    destinatario: Option<&AnyObject>,
    azione: Sel,
) -> Retained<NSButton> {
    let p = match icona.and_then(|i| simbolo(i, testo)) {
        Some(immagine) => unsafe {
            NSButton::buttonWithTitle_image_target_action(&ns(testo), &immagine, destinatario, Some(azione), mtm)
        },
        None => unsafe { NSButton::buttonWithTitle_target_action(&ns(testo), destinatario, Some(azione), mtm) },
    };
    p.setControlSize(NSControlSize::Regular);
    p
}

/// Una pila di viste, in colonna (`verticale`) o in fila.
pub fn pila(mtm: MainThreadMarker, verticale: bool, spazio: f64) -> Retained<NSStackView> {
    let p = NSStackView::new(mtm);
    p.setOrientation(if verticale {
        NSUserInterfaceLayoutOrientation::Vertical
    } else {
        NSUserInterfaceLayoutOrientation::Horizontal
    });
    p.setSpacing(spazio);
    p
}

/// Uno spazio vuoto che in una pila in fila si allarga e spinge il resto ai lati.
pub fn molla(mtm: MainThreadMarker) -> Retained<NSView> {
    let v = NSView::new(mtm);
    v.setContentHuggingPriority_forOrientation(1.0, NSLayoutConstraintOrientation::Horizontal);
    v.setContentHuggingPriority_forOrientation(1.0, NSLayoutConstraintOrientation::Vertical);
    v
}

/// Larghezza e/o altezza fisse.
pub fn misura(v: &NSView, larga: Option<f64>, alta: Option<f64>) {
    if let Some(l) = larga {
        v.widthAnchor().constraintEqualToConstant(l).setActive(true);
    }
    if let Some(a) = alta {
        v.heightAnchor().constraintEqualToConstant(a).setActive(true);
    }
}

/// Mette `figlia` dentro `madre` e la attacca ai quattro bordi, con i margini dati.
pub fn aggancia(figlia: &NSView, madre: &NSView, margini: NSEdgeInsets) {
    figlia.setTranslatesAutoresizingMaskIntoConstraints(false);
    madre.addSubview(figlia);
    figlia
        .leadingAnchor()
        .constraintEqualToAnchor_constant(&madre.leadingAnchor(), margini.left)
        .setActive(true);
    figlia
        .trailingAnchor()
        .constraintEqualToAnchor_constant(&madre.trailingAnchor(), -margini.right)
        .setActive(true);
    figlia
        .topAnchor()
        .constraintEqualToAnchor_constant(&madre.topAnchor(), margini.top)
        .setActive(true);
    figlia
        .bottomAnchor()
        .constraintEqualToAnchor_constant(&madre.bottomAnchor(), -margini.bottom)
        .setActive(true);
}

pub fn margini(tutti: f64) -> NSEdgeInsets {
    NSEdgeInsets {
        top: tutti,
        left: tutti,
        bottom: tutti,
        right: tutti,
    }
}

/// Toglie tutte le viste da una pila.
pub fn svuota(p: &NSStackView) {
    for v in p.arrangedSubviews().iter() {
        p.removeArrangedSubview(&v);
        v.removeFromSuperview();
    }
}

/// Fa `lavoro` sul thread principale, quando ci arriva (da un thread qualsiasi).
pub fn sul_principale(lavoro: impl FnOnce() + Send + 'static) {
    dispatch2::DispatchQueue::main().exec_async(lavoro);
}

/// Chiama `azione` su `destinatario` ogni `secondi`, sul thread principale.
pub fn ogni(secondi: f64, destinatario: &AnyObject, azione: Sel) -> Retained<NSTimer> {
    unsafe {
        NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
            secondi,
            destinatario,
            azione,
            None,
            true,
        )
    }
}

/// Avvia l'applicazione: icona nel Dock, il delegato, la barra dei menu, il ciclo degli eventi.
/// Non torna finché il programma non si chiude.
pub fn avvia(
    mtm: MainThreadMarker,
    delegato: &ProtocolObject<dyn NSApplicationDelegate>,
    menu: impl FnOnce(&NSApplication),
) {
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    app.setDelegate(Some(delegato));
    menu(&app);
    app.run();
}

/// Il thread principale: le finestre si toccano solo da lì.
pub fn principale() -> MainThreadMarker {
    MainThreadMarker::new().expect("solo dal thread principale")
}

/// `v` larga quanto `altra` (per le righe di una pila in colonna, che altrimenti restano strette).
pub fn stessa_larghezza(v: &NSView, altra: &NSView) {
    v.widthAnchor().constraintEqualToAnchor(&altra.widthAnchor()).setActive(true);
}

/// Una vista che scorre in verticale, con dentro una pila in colonna che parte dall'alto
/// ed è larga quanto lo spazio visibile. Si riempie la pila; lo scorrimento va nella finestra.
pub fn scorrevole(mtm: MainThreadMarker, spazio: f64) -> (Retained<objc2_app_kit::NSScrollView>, Retained<NSStackView>) {
    let s = objc2_app_kit::NSScrollView::new(mtm);
    s.setHasVerticalScroller(true);
    s.setAutohidesScrollers(true);
    s.setDrawsBackground(false);
    let foglio = super::Ribaltata::new(mtm);
    foglio.setTranslatesAutoresizingMaskIntoConstraints(false);
    s.setDocumentView(Some(&foglio));
    let clip = s.contentView();
    foglio.leadingAnchor().constraintEqualToAnchor(&clip.leadingAnchor()).setActive(true);
    foglio.trailingAnchor().constraintEqualToAnchor(&clip.trailingAnchor()).setActive(true);
    foglio.topAnchor().constraintEqualToAnchor(&clip.topAnchor()).setActive(true);
    let p = pila(mtm, true, spazio);
    p.setAlignment(objc2_app_kit::NSLayoutAttribute::Leading);
    aggancia(&p, &foglio, NSEdgeInsets { top: 0.0, left: 0.0, bottom: 0.0, right: 0.0 });
    s.setContentHuggingPriority_forOrientation(1.0, NSLayoutConstraintOrientation::Vertical);
    (s, p)
}

/// L'etichetta di un controllo o di una voce di menu che ha chiamato un comando (`tag()`).
pub fn etichetta_di(mittente: Option<&objc2::runtime::AnyObject>) -> isize {
    match mittente {
        Some(m) => unsafe { objc2::msg_send![m, tag] },
        None => 0,
    }
}
