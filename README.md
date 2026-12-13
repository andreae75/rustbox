<p align="center"><img src="plancia/icone/plancia.png" width="96" alt="The Rustbox gear with a ship's wheel"></p>

# Rustbox

A small family of desktop programs written in Rust. Each one does a single job, does it
well, and looks like it belongs with the others. This repository holds what they share:

- **`rustbox`**, the library: settings files, interface language, "only one copy open",
  native macOS windows, and opening the control panel;
- **Plancia** (Italian for a ship's *bridge*), the control panel where the programs'
  settings live.

<p align="center">
  <img src="docs/plancia.png" width="640"
       alt="Plancia: the list of programs on the left, the selected program's settings on the right">
</p>

## The manifesto

These are the rules every Rustbox program follows.

1. **Small and simple.** One job per program. Keep the good ideas of older software
   (fast start, few clicks, no account, no ads) and leave out the rest.
2. **Rust, MIT, on GitHub.** Every program is written in Rust and released under the
   MIT license.
3. **Native on every desktop.** A shared core holds the logic, and each system gets its own
   native window: WinUI 3 on Windows, GTK4 on Linux (GNOME first), AppKit on macOS.
4. **Six languages.** Italian, English, German, Spanish, French and European Portuguese.
   You choose once for all programs in Plancia, or they follow the system.
5. **One look.** A rust-coloured gear icon with an original drawing that says what the
   program does.
6. **Settings in one place.** Programs keep no settings screens of their own: a gear icon
   in each one opens Plancia on its page.
7. **Shared code lives here.** Anything two programs need goes into the `rustbox` library,
   not into a copy.
8. **Tried before released.** A release goes out only after it has been used for real.
9. **Honest about how it's made.** The code is written with the help of AI (Claude), and
   every README says so.

## The programs

| | Program | What it does | Windows | Linux | macOS | Source |
|---|---|---|---|---|---|---|
| <img src="plancia/icone/plancia.png" width="32"> | **Plancia** | The control panel: settings for every program | ✓ | planned | ✓ | here (Windows), [andreae75/plancia](https://github.com/andreae75/plancia) (macOS) |
| <img src="plancia/icone/ferry.png" width="32"> | **Ferry** | Copies and moves files with a real queue, pause and resume, and a speed graph | ✓ | ✓ | in progress | [andreae75/ferry](https://github.com/andreae75/ferry) |
| <img src="plancia/icone/rustabile.png" width="32"> | **Rustabile** | A mini music player, with internet radio | ✓ | ✓ | in progress | [andreae75/rustabile](https://github.com/andreae75/rustabile) |
| <img src="plancia/icone/rusttop.png" width="32"> | **Rusttop** | A simple task manager: processes, CPU and memory graphs | — | ✓ | — | [andreae75/rusttop](https://github.com/andreae75/rusttop) |
| <img src="plancia/icone/portolano.png" width="32"> | **Portolano** | Shows Markdown documents laid out like a book, with [Typst](https://typst.app) | ✓ | planned | planned | [andreae75/portolano](https://github.com/andreae75/portolano) |
| <img src="plancia/icone/retino.png" width="32"> | **Retino** | A comic reader for CBZ/CBR files and image folders | ✓ | planned | planned | [andreae75/retino](https://github.com/andreae75/retino) |
| <img src="plancia/icone/pescatore.png" width="32"> | **Pescatore** | Downloads image galleries from a few websites; waits in the system tray and offers to fetch a link you copy | ✓ | ✓ | planned | [andreae75/pescatore](https://github.com/andreae75/pescatore) |

A PDF viewer is next.

## The `rustbox` library

```rust
use rustbox::impostazioni::{Ini, una_copia};

// A program's own settings file, on its group.
let settings = Ini::di("retino", "Retino");
let resume = settings.sì_o_no("riprendi", true);

// "Only one copy open": hand the file to the running copy and quit.
#[cfg(windows)]
if una_copia(&settings) && rustbox::unica::passata_a_quella_aperta("retino", &files) {
    return;
}

// The language chosen in Plancia, or the system's.
let language = rustbox::lingua();

// The gear icon in each program.
rustbox::plancia::apri("retino");
```

| Part | What it does |
|---|---|
| `impostazioni` | Reads and writes the programs' `.ini` files, changing only the keys it is asked to |
| `Lingua`, `lingua()` | The interface language: `RUSTBOX_LINGUA`, then Plancia's choice, then the system's |
| `plancia` | Opens Plancia, which sits in the same folder as the programs, on a program's page |
| `unica` (Windows) | Only one copy open: a second start passes its file to the first window |
| `finestra` (Windows) | The window icon, taken from the executable |
| `mac` (macOS) | Native AppKit windows: the menu bar in six languages, views AppKit lacks, SF Symbols buttons, Finder and the other apps |

On macOS there are also two small tools in `src/bin`: `svg-png` draws a program's icon, and
`predefinita` makes an app the default for some file types. `mac/crea-app.sh` builds a
program's `.app` and puts it in `~/Applications/Rustbox`.

The code and its comments are in Italian, like the rest of Rustbox.

### The settings files

Each program has its own `impostazioni.ini`, in a folder named after it inside the system's
configuration directory (`%APPDATA%` on Windows, `~/.config` on Linux,
`~/Library/Application Support` on macOS). What all programs share is in the `rustbox` folder:

```ini
; rustbox/impostazioni.ini
[Rustbox]
lingua=auto        ; auto, it, en, de, es, fr or pt
una_copia=true

; retino/impostazioni.ini
[Retino]
riprendi=true
una_copia=generale ; generale (follow the shared setting), true or false

; portolano/impostazioni.ini
[Portolano]
pagina=a4          ; a4, us-letter or a5
```

Plancia writes them; each program reads its own when it starts. A missing entry means the
program's default.

## Building

```
cargo build --release -p plancia
```

On Windows this builds a single `Plancia.exe`, which uses the Windows App Runtime that is
already installed. Put it in the same folder as the other programs (for example
`C:\Bin\Rustbox`): that is where their gear icon looks for it.

A program uses the library through Git:

```toml
rustbox = { git = "https://github.com/andreae75/rustbox" }
```

## License

MIT. The code is written with the help of AI (Claude).
