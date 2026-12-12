//! `predefinita ID.DELL.APP TIPO...`: l'app che il Finder usa per aprire quei tipi di file
//! (identificatori come `public.mp3` o `org.xiph.flac`), come «Usa sempre» in «Apri con».

#[cfg(target_os = "macos")]
fn main() {
    use objc2_foundation::NSString;

    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        fn LSSetDefaultRoleHandlerForContentType(tipo: *const NSString, ruoli: u32, app: *const NSString) -> i32;
        fn LSCopyDefaultRoleHandlerForContentType(tipo: *const NSString, ruoli: u32) -> *mut NSString;
    }
    /// Tutti i ruoli: aprire, mostrare, modificare.
    const TUTTI: u32 = 0xFFFF_FFFF;

    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 2 {
        eprintln!("uso: predefinita ID.DELL.APP TIPO...");
        std::process::exit(2);
    }
    // `predefinita --chi TIPO...`: quale app li apre adesso.
    if a[0] == "--chi" {
        for tipo in &a[1..] {
            let t = NSString::from_str(tipo);
            let chi = unsafe { LSCopyDefaultRoleHandlerForContentType(&*t, TUTTI) };
            let chi = unsafe { objc2::rc::Retained::from_raw(chi) }.map_or("(nessuna)".to_string(), |s| s.to_string());
            println!("{tipo} → {chi}");
        }
        return;
    }
    let app = NSString::from_str(&a[0]);
    let mut errori = 0;
    for tipo in &a[1..] {
        let t = NSString::from_str(tipo);
        let esito = unsafe { LSSetDefaultRoleHandlerForContentType(&*t, TUTTI, &*app) };
        if esito == 0 {
            println!("{tipo} → {}", a[0]);
        } else {
            eprintln!("{tipo}: errore {esito}");
            errori += 1;
        }
    }
    std::process::exit(if errori == 0 { 0 } else { 1 });
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("predefinita serve solo sul Mac.");
}
