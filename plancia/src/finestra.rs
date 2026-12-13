//! La finestra: a sinistra l'elenco (Generale e i programmi), a destra la pagina scelta
//! con l'icona grande del programma, il pulsante per aprirlo e le sue impostazioni.
//! Ogni scelta si salva subito: Generale nel file comune di Rustbox, il resto in quello
//! del programma (`rustbox::impostazioni`), dove il programma la legge all'avvio.

use std::collections::HashMap;
use std::path::PathBuf;

use rustbox::TUTTE;
use rustbox::impostazioni::{self, Ini};
use windows_reactor::*;

use crate::testi::{Testo, t};

/// Un programma di Rustbox: la sezione nelle impostazioni, il nome, l'eseguibile, l'icona.
struct Programma {
    sezione: &'static str,
    nome: &'static str,
    eseguibile: &'static str,
    descrizione: Testo,
    icona: &'static [u8],
}

const PROGRAMMI: [Programma; 5] = [
    Programma {
        sezione: "pescatore",
        nome: "Pescatore",
        eseguibile: "Pescatore.exe",
        descrizione: Testo::DescrizionePescatore,
        icona: include_bytes!("../icone/pescatore.png"),
    },
    Programma {
        sezione: "retino",
        nome: "Retino",
        eseguibile: "Retino.exe",
        descrizione: Testo::DescrizioneRetino,
        icona: include_bytes!("../icone/retino.png"),
    },
    Programma {
        sezione: "portolano",
        nome: "Portolano",
        eseguibile: "Portolano.exe",
        descrizione: Testo::DescrizionePortolano,
        icona: include_bytes!("../icone/portolano.png"),
    },
    Programma {
        sezione: "ferry",
        nome: "Ferry",
        eseguibile: "Ferry.exe",
        descrizione: Testo::DescrizioneFerry,
        icona: include_bytes!("../icone/ferry.png"),
    },
    Programma {
        sezione: "rustabile",
        nome: "Rustabile",
        eseguibile: "Rustabile.exe",
        descrizione: Testo::DescrizioneRustabile,
        icona: include_bytes!("../icone/rustabile.png"),
    },
];

const ICONA_PLANCIA: &[u8] = include_bytes!("../icone/plancia.png");

/// I formati di Portolano: valore nelle impostazioni (quello di Typst) e nome.
const FORMATI: [(&str, Option<&str>); 3] =
    [("a4", Some("A4")), ("us-letter", None), ("a5", Some("A5"))];

#[derive(Clone)]
enum Messaggio {
    Pagina(Option<String>),
    /// Sezione, chiave, valore: si salva subito.
    Imposta(&'static str, &'static str, String),
    Avvia(&'static str),
    ApriCartella,
    ProgrammiPredefiniti,
    Pronta,
}

/// La pagina Generale; le altre si chiamano come la cartella delle impostazioni del programma.
const GENERALE: &str = "generale";

/// I file aperti, uno per pagina: quello comune per Generale, quello del programma per le altre.
struct Impostazioni(HashMap<&'static str, Ini>);

impl Impostazioni {
    fn carica() -> Self {
        let mut file = HashMap::from([(GENERALE, impostazioni::comuni())]);
        for p in PROGRAMMI {
            file.insert(p.sezione, Ini::di(p.sezione, p.nome));
        }
        Impostazioni(file)
    }

    fn testo(&self, sezione: &str, chiave: &str) -> Option<&str> {
        self.0.get(sezione)?.leggi(chiave)
    }

    fn si_no(&self, sezione: &str, chiave: &str, predefinito: bool) -> bool {
        self.0
            .get(sezione)
            .map_or(predefinito, |f| f.sì_o_no(chiave, predefinito))
    }

    fn imposta(&mut self, sezione: &str, chiave: &str, valore: &str) -> std::io::Result<()> {
        match self.0.get_mut(sezione) {
            Some(f) => {
                f.scrivi(chiave, valore);
                f.salva()
            }
            None => Ok(()),
        }
    }
}

struct Plancia {
    pagina: String,
    impostazioni: Impostazioni,
    errore: Option<String>,
}

fn cartella() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(PathBuf::from))
        .unwrap_or_default()
}

fn icona(byte: &'static [u8], lato: f64) -> Image {
    Image::new()
        .source_data(EncodedImage::new(byte.to_vec()))
        .width(lato)
        .height(lato)
}

impl Plancia {
    /// Una riga delle impostazioni: titolo e spiegazione a sinistra, il controllo a destra,
    /// una linea sottile sopra.
    fn riga(titolo: &str, spiegazione: &str, controllo: View) -> View {
        Border::new()
            .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
            .border_brush(ThemeBrush::CardStroke)
            .padding(Thickness::new(0.0, 12.0, 0.0, 12.0))
            .content(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(16.0)
                    .children((
                        StackPanel::new()
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                TextBlock::new()
                                    .text(titolo)
                                    .text_wrapping(TextWrapping::Wrap),
                                TextBlock::new()
                                    .text(spiegazione)
                                    .font_size(12.0)
                                    .opacity(0.7)
                                    .text_wrapping(TextWrapping::Wrap),
                            )),
                        Border::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .content(controllo),
                    )),
            )
            .into()
    }

    fn interruttore(
        &self,
        vista: &mut ViewContext<Self>,
        sezione: &'static str,
        chiave: &'static str,
        predefinito: bool,
    ) -> View {
        // WinUI scrive «On/Off» nella lingua di Windows: lo nascondiamo stringendo
        // l'interruttore e scriviamo «Sì/No» nella lingua di Rustbox, come Impostazioni di Windows.
        let si = self.impostazioni.si_no(sezione, chiave, predefinito);
        let interruttore: View = ToggleSwitch::new()
            .is_on(si)
            .min_width(0.0)
            .width(44.0)
            .on_toggled(
                vista.callback(move |si: bool| Messaggio::Imposta(sezione, chiave, si.to_string())),
            )
            .into();
        StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(12.0)
            .children((
                TextBlock::new()
                    .text(t(if si { Testo::Si } else { Testo::No }))
                    .vertical_alignment(VerticalAlignment::Center),
                interruttore,
            ))
            .into()
    }

    /// Una scelta fra `valori`, mostrati con `nomi`; vale `valori[0]` se non c'è.
    fn tendina(
        &self,
        vista: &mut ViewContext<Self>,
        sezione: &'static str,
        chiave: &'static str,
        valori: Vec<&'static str>,
        nomi: Vec<String>,
    ) -> View {
        let attuale = self.impostazioni.testo(sezione, chiave);
        let scelto = valori.iter().position(|v| Some(*v) == attuale).unwrap_or(0);
        ComboBox::new()
            .items_source(nomi)
            .selected_index(scelto)
            .min_width(200.0)
            .on_selection_changed(vista.callback(move |i: Option<usize>| match i {
                Some(i) => Messaggio::Imposta(sezione, chiave, valori[i].to_string()),
                None => Messaggio::Pagina(None),
            }))
            .into()
    }

    fn una_copia(&self, vista: &mut ViewContext<Self>, sezione: &'static str) -> View {
        Self::riga(
            t(Testo::UnaCopia),
            t(Testo::UnaCopiaSpiegazione),
            self.tendina(
                vista,
                sezione,
                "una_copia",
                vec!["generale", "true", "false"],
                vec![
                    t(Testo::ComeInGenerale).into(),
                    t(Testo::Si).into(),
                    t(Testo::No).into(),
                ],
            ),
        )
    }

    fn intestazione(vista: &mut ViewContext<Self>, p: &Programma) -> View {
        let installato = cartella().join(p.eseguibile).is_file();
        Grid::new()
            .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .column_spacing(16.0)
            .margin(Thickness::new(0.0, 0.0, 0.0, 16.0))
            .children((
                icona(p.icona, 56.0),
                StackPanel::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children((
                        TextBlock::new()
                            .text(p.nome)
                            .font_size(26.0)
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new().text(t(p.descrizione)).opacity(0.7),
                    )),
                if installato {
                    Button::new()
                        .style(ButtonStyle::Accent)
                        .grid_column(2)
                        .vertical_alignment(VerticalAlignment::Center)
                        .on_click(vista.message(Messaggio::Avvia(p.eseguibile)))
                        .content(format!("{} {}", t(Testo::Apri), p.nome))
                } else {
                    View::empty()
                },
            ))
            .into()
    }

    fn generale(&self, vista: &mut ViewContext<Self>) -> View {
        let mut valori = vec!["auto"];
        let mut nomi = vec![t(Testo::Automatica).to_string()];
        for l in TUTTE {
            valori.push(l.codice());
            nomi.push(l.nome().into());
        }
        StackPanel::new()
            .children((
                Grid::new()
                    .columns([GridLength::Auto, GridLength::STAR])
                    .column_spacing(16.0)
                    .margin(Thickness::new(0.0, 0.0, 0.0, 16.0))
                    .children((
                        icona(ICONA_PLANCIA, 56.0),
                        StackPanel::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                TextBlock::new()
                                    .text(t(Testo::Generale))
                                    .font_size(26.0)
                                    .font_weight(FontWeight::SEMI_BOLD),
                                TextBlock::new()
                                    .text(t(Testo::GeneraleSpiegazione))
                                    .opacity(0.7)
                                    .text_wrapping(TextWrapping::Wrap),
                            )),
                    )),
                Self::riga(
                    t(Testo::Lingua),
                    t(Testo::LinguaSpiegazione),
                    self.tendina(vista, GENERALE, "lingua", valori, nomi),
                ),
                Self::riga(
                    t(Testo::UnaCopia),
                    t(Testo::UnaCopiaSpiegazione),
                    self.interruttore(vista, GENERALE, "una_copia", true),
                ),
                Self::riga(
                    t(Testo::ProgrammiPredefiniti),
                    t(Testo::ProgrammiPredefinitiSpiegazione),
                    Button::new()
                        .on_click(vista.message(Messaggio::ProgrammiPredefiniti))
                        .content(t(Testo::Scegli))
                        .into(),
                ),
                Self::riga(
                    t(Testo::Cartella),
                    &cartella().display().to_string(),
                    Button::new()
                        .on_click(vista.message(Messaggio::ApriCartella))
                        .content(t(Testo::ApriCartella))
                        .into(),
                ),
            ))
            .into()
    }

    fn programma(&self, vista: &mut ViewContext<Self>, p: &Programma) -> View {
        let impostazioni: View = match p.sezione {
            "retino" => StackPanel::new()
                .children((
                    Self::riga(
                        t(Testo::Riprendi),
                        t(Testo::RiprendiSpiegazione),
                        self.interruttore(vista, "retino", "riprendi", true),
                    ),
                    self.una_copia(vista, "retino"),
                ))
                .into(),
            "portolano" => StackPanel::new()
                .children((
                    Self::riga(
                        t(Testo::FormatoPagina),
                        t(Testo::FormatoPaginaSpiegazione),
                        self.tendina(
                            vista,
                            "portolano",
                            "pagina",
                            FORMATI.iter().map(|f| f.0).collect(),
                            FORMATI
                                .iter()
                                .map(|f| f.1.unwrap_or(t(Testo::Lettera)).to_string())
                                .collect(),
                        ),
                    ),
                    self.una_copia(vista, "portolano"),
                ))
                .into(),
            _ => Border::new()
                .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
                .border_brush(ThemeBrush::CardStroke)
                .padding(Thickness::new(0.0, 12.0, 0.0, 0.0))
                .content(
                    TextBlock::new()
                        .text(t(Testo::AncoraNelProgramma))
                        .opacity(0.7)
                        .text_wrapping(TextWrapping::Wrap),
                )
                .into(),
        };
        StackPanel::new()
            .children((Self::intestazione(vista, p), impostazioni))
            .into()
    }

    /// Una voce dell'elenco. L'icona sta nel contenuto e non nello spazio delle icone di
    /// WinUI, che la terrebbe a 16 pixel: qui è a 32×32.
    fn voce(tag: &str, nome: &str, immagine: &'static [u8], scelta: bool) -> View {
        NavigationViewItem::new().tag(tag).is_selected(scelta).slot(
            NavigationViewItemSlot::Content,
            StackPanel::new()
                .orientation(Orientation::Horizontal)
                .spacing(12.0)
                .margin(Thickness::new(-8.0, 6.0, 0.0, 6.0))
                .children((
                    icona(immagine, 32.0),
                    TextBlock::new()
                        .text(nome)
                        .vertical_alignment(VerticalAlignment::Center),
                )),
        )
    }
}

impl Component for Plancia {
    type Input = ();
    type Message = Messaggio;

    fn create(_: &(), contesto: &ComponentContext<Self>) -> Self {
        // L'icona si mette quando la finestra esiste già.
        contesto.spawn_background(|_| {
            std::thread::sleep(std::time::Duration::from_millis(250));
            Messaggio::Pronta
        });
        let pagina = rustbox::plancia::pagina_chiesta()
            .filter(|p| PROGRAMMI.iter().any(|q| q.sezione == p))
            .unwrap_or_else(|| GENERALE.into());
        Plancia {
            pagina,
            impostazioni: Impostazioni::carica(),
            errore: None,
        }
    }

    fn update(&mut self, messaggio: Messaggio, _: &ComponentContext<Self>) {
        match messaggio {
            Messaggio::Pagina(Some(p)) => self.pagina = p,
            Messaggio::Pagina(None) => {}
            Messaggio::Imposta(sezione, chiave, valore) => {
                self.errore = self
                    .impostazioni
                    .imposta(sezione, chiave, &valore)
                    .err()
                    .map(|e| e.to_string());
            }
            Messaggio::Avvia(eseguibile) => {
                let _ = std::process::Command::new(cartella().join(eseguibile)).spawn();
            }
            Messaggio::ApriCartella => {
                let _ = std::process::Command::new("explorer")
                    .arg(cartella())
                    .spawn();
            }
            Messaggio::Pronta => rustbox::finestra::icona(),
            Messaggio::ProgrammiPredefiniti => {
                let _ = std::process::Command::new("explorer")
                    .arg("ms-settings:defaultapps")
                    .spawn();
            }
        }
    }

    fn view(&self, _: &(), vista: &mut ViewContext<Self>) -> View {
        vista.window_title("Plancia — Rustbox");
        vista.window_visuals(
            WindowVisuals::new()
                .client_size(860.0, 600.0)
                .backdrop(WindowBackdrop::Mica),
        );
        let mut voci = vec![(
            0u64,
            Self::voce(
                GENERALE,
                t(Testo::Generale),
                ICONA_PLANCIA,
                self.pagina == GENERALE,
            ),
        )];
        for (i, p) in PROGRAMMI.iter().enumerate() {
            voci.push((
                i as u64 + 1,
                Self::voce(p.sezione, p.nome, p.icona, self.pagina == p.sezione),
            ));
        }
        let pagina = match PROGRAMMI.iter().find(|p| p.sezione == self.pagina) {
            Some(p) => self.programma(vista, p),
            None => self.generale(vista),
        };
        let errore: View = match &self.errore {
            Some(e) => InfoBar::new()
                .severity(InfoBarSeverity::Error)
                .message(e.clone())
                .is_open(true)
                .into(),
            None => View::empty(),
        };
        NavigationView::new()
            .pane_display_mode(NavigationViewPaneDisplayMode::Left)
            .is_settings_visible(false)
            .is_pane_toggle_button_visible(false)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .open_pane_length(220.0)
            .on_selected_tag_changed(vista.callback(Messaggio::Pagina))
            .slots([
                SlotView::collection(NavigationViewSlot::MenuItems, voci),
                SlotView::new(
                    NavigationViewSlot::Content,
                    ScrollViewer::new().content(
                        StackPanel::new()
                            .margin(Thickness::new(32.0, 24.0, 32.0, 24.0))
                            .max_width(720.0)
                            .horizontal_alignment(HorizontalAlignment::Left)
                            .children((errore, pagina)),
                    ),
                ),
            ])
    }
}

pub fn avvia() {
    if let Err(e) = App::run_component::<Plancia>(()) {
        eprintln!("Impossibile aprire la finestra: {e}");
    }
}
