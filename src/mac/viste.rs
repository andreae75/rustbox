//! Tre viste che AppKit non ha già pronte.

use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{ClassType, DefinedClass, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSBezierPath, NSColor, NSDragOperation, NSDraggingInfo, NSPasteboardTypeFileURL, NSStackView,
    NSView,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSRect, NSURL};

define_class!(
    /// Una vista che conta dall'alto: il contenuto di uno scorrimento parte in cima.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "RustboxRibaltata"]
    pub struct Ribaltata;

    impl Ribaltata {
        #[unsafe(method(isFlipped))]
        fn ribaltata(&self) -> bool {
            true
        }
    }
);

impl Ribaltata {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

define_class!(
    /// Una pila con lo sfondo arrotondato e il bordo sottile: una scheda, come le
    /// «card» di WinUI. Segue il tema chiaro o scuro da sola.
    #[unsafe(super(NSStackView))]
    #[thread_kind = MainThreadOnly]
    #[name = "RustboxRiquadro"]
    pub struct Riquadro;

    impl Riquadro {
        #[unsafe(method(drawRect:))]
        fn disegna(&self, _: NSRect) {
            let b = self.bounds();
            let dentro = NSRect::new(
                objc2_foundation::NSPoint::new(b.origin.x + 0.5, b.origin.y + 0.5),
                objc2_foundation::NSSize::new(b.size.width - 1.0, b.size.height - 1.0),
            );
            let forma = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(dentro, 8.0, 8.0);
            NSColor::controlBackgroundColor().setFill();
            forma.fill();
            NSColor::separatorColor().setStroke();
            forma.setLineWidth(1.0);
            forma.stroke();
        }
    }
);

impl Riquadro {
    /// In fila, con 10 punti di margine dentro.
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        let r: Retained<Self> = unsafe { msg_send![super(this), init] };
        r.setEdgeInsets(super::margini(10.0));
        r.setSpacing(12.0);
        r
    }

    pub fn come_pila(&self) -> &NSStackView {
        self
    }
}

pub struct AlRilascio(Box<dyn Fn(Vec<PathBuf>)>);

define_class!(
    /// Una vista che riceve i file trascinati dal Finder e li passa a una funzione.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "RustboxBersaglio"]
    #[ivars = AlRilascio]
    pub struct Bersaglio;

    impl Bersaglio {
        #[unsafe(method(draggingEntered:))]
        fn entra(&self, info: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            if file_trascinati(info).is_empty() {
                NSDragOperation::None
            } else {
                NSDragOperation::Copy
            }
        }

        #[unsafe(method(performDragOperation:))]
        fn rilascia(&self, info: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            let file = file_trascinati(info);
            let ci_sono = !file.is_empty();
            if ci_sono {
                (self.ivars().0)(file);
            }
            ci_sono
        }
    }
);

impl Bersaglio {
    pub fn new(mtm: MainThreadMarker, al_rilascio: impl Fn(Vec<PathBuf>) + 'static) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(AlRilascio(Box::new(al_rilascio)));
        let v: Retained<Self> = unsafe { msg_send![super(this), init] };
        let tipi = NSArray::from_slice(&[unsafe { NSPasteboardTypeFileURL }]);
        v.registerForDraggedTypes(&tipi);
        v
    }
}

fn file_trascinati(info: &ProtocolObject<dyn NSDraggingInfo>) -> Vec<PathBuf> {
    let tavola = info.draggingPasteboard();
    let classi = NSArray::from_slice(&[NSURL::class()]);
    let Some(oggetti) = (unsafe { tavola.readObjectsForClasses_options(&classi, None) }) else {
        return Vec::new();
    };
    oggetti
        .iter()
        .filter_map(|o| o.downcast::<NSURL>().ok())
        .filter_map(|u| u.path().map(|p| PathBuf::from(p.to_string())))
        .collect()
}
