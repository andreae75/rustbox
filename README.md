# Rustbox

La parte comune dei programmini in Rust della raccolta **Rustbox**, tra cui
[Ferry](https://github.com/andreae75/ferry) (copia e sposta file) e
[Rustabile](https://github.com/andreae75/rustabile) (musica).

Ogni programma tiene il suo nucleo, cioè quello che fa, e una finestra per sistema.
Questa libreria raccoglie il contorno, per non riscriverlo ogni volta.

## Cosa c'è

- `Lingua`: le sei lingue di Rustbox (italiano, inglese, tedesco, spagnolo, francese,
  portoghese) e la scelta da quelle preferite del sistema.
- `mac` (solo su macOS, AppKit nativo con le crate `objc2`):
  - `Barra`: la barra dei menu, con il menu dell'app, Archivio, Composizione, Vista e
    Finestra già pronti nelle sei lingue;
  - `Ribaltata`, `Riquadro`, `Bersaglio`: una vista che conta dall'alto per i contenuti che
    scorrono, una scheda con lo sfondo arrotondato, una vista che riceve i file trascinati;
  - etichette, pulsanti con icone SF Symbols, pile, vincoli, Finder, browser, scelta di
    file e cartelle, le altre app di Rustbox;
  - `mac/crea-app.sh`: crea l'app (`.app` con icona, tipi di file e firma locale) di un
    programma, dalla sua cartella, leggendo `macos/app.conf`, e la mette in
    `~/Applications/Rustbox`. L'icona la disegna `svg-png` (in `src/bin`), che trasforma
    l'SVG del programma in un PNG da 1024 punti su fondo trasparente con AppKit.
  - `predefinita ID.DELL.APP TIPO...` (in `src/bin`): fa aprire al Finder quei tipi di file
    con quell'app, come «Usa sempre» in «Apri con».

## Usarla

```toml
[target.'cfg(target_os = "macos")'.dependencies]
rustbox = { git = "https://github.com/andreae75/rustbox" }
```

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
