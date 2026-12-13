//! Quello che windows-reactor non offre per la finestra e chiediamo direttamente a Windows.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumThreadWindows, GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED, LoadImageW,
    SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
};
use windows::core::{BOOL, PCWSTR};

/// L'icona dentro l'eseguibile (la mette `build.rs` con il numero 1), a ogni finestra del thread.
pub fn icona() {
    unsafe extern "system" fn a_una(h: HWND, _: LPARAM) -> BOOL {
        unsafe {
            let Ok(modulo) = GetModuleHandleW(None) else {
                return false.into();
            };
            for (tipo, misura) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
                let lato = GetSystemMetrics(misura);
                if let Ok(icona) = LoadImageW(
                    Some(modulo.into()),
                    PCWSTR(1 as *const u16),
                    IMAGE_ICON,
                    lato,
                    lato,
                    LR_SHARED,
                ) {
                    SendMessageW(
                        h,
                        WM_SETICON,
                        Some(WPARAM(tipo as usize)),
                        Some(LPARAM(icona.0 as isize)),
                    );
                }
            }
        }
        true.into()
    }
    unsafe {
        let _ = EnumThreadWindows(GetCurrentThreadId(), Some(a_una), LPARAM(0));
    }
}
