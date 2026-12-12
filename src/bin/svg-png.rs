//! `svg-png ICONA.svg ICONA.png 1024`: disegna un SVG a tutta grandezza, su fondo trasparente,
//! con il margine delle icone di macOS.
//! Lo usa `mac/crea-app.sh` per l'icona delle app (Quick Look la metteva piccola su un foglio bianco).

#[cfg(target_os = "macos")]
fn main() {
    use objc2::AnyThread;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext, NSImage};
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

    let a: Vec<String> = std::env::args().collect();
    if a.len() != 4 {
        eprintln!("uso: svg-png ICONA.svg ICONA.png MISURA");
        std::process::exit(2);
    }
    let n: isize = a[3].parse().expect("la misura è un numero");
    let immagine = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(&a[1]))
        .unwrap_or_else(|| panic!("non riesco a leggere {}", a[1]));
    let foglio = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            n,
            n,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }
    .expect("foglio di disegno");
    let contesto = NSGraphicsContext::graphicsContextWithBitmapImageRep(&foglio).expect("contesto di disegno");
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&contesto));
    // Come le icone di macOS: il disegno occupa il 90% del riquadro, centrato.
    let lato = n as f64;
    let bordo = lato * 0.05;
    let disegno = lato - 2.0 * bordo;
    immagine.drawInRect(NSRect::new(NSPoint::new(bordo, bordo), NSSize::new(disegno, disegno)));
    contesto.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();
    let png = unsafe { foglio.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }
        .expect("PNG");
    std::fs::write(&a[2], png.to_vec()).expect("scrittura del PNG");
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("svg-png serve solo sul Mac.");
}
