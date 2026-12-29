# Ausgabe pro App (`audio-router`) – eigene Sidebar-Audiokarte

> **Lokaler Custom-Build von Mandara** (Basis: Upstream-Release `v0.73.0`, Commit `ea1203ffcf12`, offizielles GitHub-Release vom 29.12.2026).
> Diese Datei dokumentiert, warum es dieses zusätzliche Widget gibt, wie es aufgebaut ist,
> wie es gebaut, getestet, zurückgerollt und auf neue Mandara-Versionen portiert wird.

| Eckdaten | Wert |
|---|---|
| **Anzeigename** | „Ausgabe pro App“ (englisch im Katalog: `Per-app output`) |
| **Plugin-ID** | `audio-router` |
| **Art** | Reine Sidebar-Karte (`zone: None`, `bar: None`, `panel: None`) – kein Bar-Icon, kein separates Sound-Panel |
| **Standardstatus** | Standardmäßig aktiviert (`enabled_by_default: true`), erscheint nur dort, wo es auf einem Tab platziert ist |
| **Git-Branch (aktiv)** | `custom/audio-router-v0.73.0` |
| **Git-Tag (aktiv)** | `custom-audio-router-v0.73.0` (annotiert; beginnt bewusst nicht mit `v`, damit Release-Skripte ihn nie als Upstream-Release lesen) |
| **Vorversion (0.61.1)** | Branch `custom/audio-router`, Tag `custom-audio-router-v0.61.1` (Commit `7dfbba872723`) – bleibt als Referenz erhalten |
| **Commit nachschlagen** | `git rev-parse custom-audio-router-v0.73.0^{commit}` bzw. `git show custom-audio-router-v0.73.0` |
| **Installierte Version** | `mandara --version` meldet `0.73.1-dev (… 13d27e33479b, content c246c473edee …)`: `mandara-version` wählt automatisch das Label `0.73.1-dev`, weil der Content-Hash des geänderten Quellbaums von Upstream-Tag `v0.73.0` abweicht – die **Basis ist exakt `v0.73.0`** plus Feature-Commit `13d27e33` (kein `-dirty`). Studio und Login-Greeter sind auf `v0.73.0` direkt in `mandara` eingelinkt. |
| **Companions** | `mandara-agent` und `mandara-wallgen` wurden aus demselben Checkout mitgebaut und installiert (melden per `--companion-info` exakt `0.73.1-dev`, wie die Shell es verlangt). Sicherung der 0.61.1-Companions: `~/.local/share/mandara/backup-0.61.1/` |
| **Sicherungs-Binaries** | Stock 0.61.1: `~/.local/bin/mandara-stock-0.61.1`; voriger Custom-Build 0.61.1: `~/.local/bin/mandara-custom-0.61.1` |
| **Quellbaum** | `~/Projects/mandara-sidebar` (Remotes: `upstream` = `theHamdiz/mandara`, `origin` = Fork `SilentNille/mandara`) |

---

## 1. Zweck und Abgrenzung: Zwei getrennte Audio-Widgets

Es existieren **zwei voneinander unabhängige Audio-Karten** für die Sidebar:

1. **`audio` – das originale Widget („Audio“)**
   - Ist im Quelltext **exakt Upstream-Stand `v0.73.0`** (`git diff v0.73.0 -- crates/mandara-ui/src/plugins/audio.rs` zeigt nur die zwei Zeilen für Modul-Einbindung und `register`-Aufruf).
   - Zeigt Ausgabe-/Mikrofonregler ohne `AUSGABE`/`MIKROFON`-Labels und nur bis zu **3 laufende** Apps (pausierte ausgeblendet), **keine Ausgabe-Chips**.
   - Der Sound-Dialog (Panel) ist ebenfalls unverändert Upstream `v0.73.0`. Dort hat Upstream inzwischen einen kleinen Button zum *Weiterschalten* auf das nächste Ausgabegerät (`output_button` in `apps.rs`, klickt zum nächsten Gerät statt direktwahl per Chip).

2. **`audio-router` – das neue Widget („Ausgabe pro App“)**
   - Existiert **nur als Sidebar-Karte**.
   - Beschriftete Geräteregler **`AUSGABE`** und **`MIKROFON`** (mit Geräte-Auswahldropdown, optionaler Sound-Visualizer im Slider wie beim neuen Stock-Sidebar-Regler).
   - Abschnitt **`APPS`** mit **allen** App-Streams (nicht nur laufenden):
     - laufende Apps oben in voller Deckkraft,
     - pausierte Apps (`corked`) unten und abgedimmt (`opacity = 0.65`), Untertitel `Paused · <Ausgabe>`,
     - je App: Icon, Name, aktueller Ausgabe-Kurzname, Prozentanzeige, Mute-Pill, Lautstärkeregler,
     - **direkte Ausgabe-Chips** (z. B. *Corsair VOID*, *Built-in Audio*, *HDMI 27E6QCA*) für Ein-Klick-Routing auf das konkret angeklickte Gerät.
   - Ein Klick auf einen Chip verschiebt **alle aktiven Streams dieser App** direkt auf das gewählte Gerät (`AudioCommand::MoveStreams(indices, target)`), ohne das Standardgerät des Systems zu ändern.

### Warum ein nativer Einbau statt eines WASM-Plugins?

- Die Sandbox-Kommando-Allowlist von WASM-Plugins lässt kein direktes `MoveStreams` pro Stream-Index für beliebige Fremd-Plugins zu.
- Eingebaute Sidebar-Karten können von außen nicht ersetzt oder mit neuer ID dupliziert werden. Tabs referenzieren **Plugin-IDs** – deshalb eigene Plugin-ID `audio-router` neben dem unangetasteten `audio`.

---

## 2. Screenshots

| Vergleich: Tab `overview` (Stock `audio`) vs. Tab `Audio` (`audio-router`) | Nur die neue Karte im Detail |
|---|---|
| ![Vergleich beider Widgets](screenshots/widget-comparison.png) | ![Neue Karte im Detail](screenshots/audio-router-card.png) |

Weitere Einzelansichten: [Stock-Karte](screenshots/stock-audio-card.png) · [Kompletter Audio-Tab](screenshots/audio-tab-sidebar.png).

*Hinweis zu Aufnahmebedingungen:* Auf dem Vergleichsbild lief ein bewusst **digital stummer Test-Stream** (`Demo Player`, WAV aus lauter `0x00`-Samples über `pw-play -P '{"application.name":"Demo Player","node.name":"demo-player"}'`), damit eine laufende App oben mit hell markiertem aktivem Chip zu sehen ist; die pausierten Apps erscheinen abgedimmt darunter. Der Test-Stream wird nach der Aufnahme immer sofort beendet. Die Screenshots wurden jeweils auf der im Text genannten Basisversion live aufgenommen – die aktuellen Bilder auf `v0.73.0` (Feature-Commit `13d27e33`). Auf `v0.73.0` rendert `volume_slider` höher als auf `0.61.1` (40 px hohe Slider-Balken), weshalb die neue Karte bei gleicher Breite (376 px inkl. Rand) höher ist.

---

## 3. Belegung der Sidebar-Tabs und Element-IDs

Zielzustand (in `~/.config/mandara/config.toml` unter `[[sidebar.tabs]]` bzw. per CLI abfragbar mit `mandara msg sidebar tab list`):

- **Tab 1 – `overview`** („Overview“, Icon `grid`):
  `quick-settings`, `weather`, `media`, **`audio`**, `resources` → **altes** Widget an Position 4.
- **Tab 2 – `new-tab`** (Name `Audio`, Icon `headphones`):
  **`audio-router`** → **nur das neue** Widget.

```bash
# Ist-Zustand prüfen
mandara msg sidebar tab list | jq '.tabs[] | {id, name, icon, widgets}'

# Bei Bedarf wiederherstellen
mandara msg sidebar tab widget add overview audio
mandara msg sidebar tab add Audio --icon headphones    # falls new-tab fehlt
mandara msg sidebar tab icon new-tab headphones
mandara msg sidebar tab widget add new-tab audio-router
mandara msg sidebar tab widget remove new-tab audio
```

Beide Karten teilen sich denselben prozessweiten `AppsTap::shared()`-Watcher. Element-IDs sind komplett getrennt:

- Gerätedropdowns: `router-out-device` / `router-in-device` (Stock: `side-out-device` / `side-in-device`)
- Regler: `router-side-out` / `router-side-in` (Stock: `side-out` / `side-in`)
- App-Reglerpräfix: `router-app` (Stock: `side-app`)
- Chips: `router-chip-<app-key>-<sink-index>`

---

## 4. Technische Umsetzung und Änderungen gegenüber `v0.73.0`

### Verhalten und verwendete Bausteine auf `v0.73.0`

- **Gerätezeilen:** Labels `t("OUTPUT")` und `t("MICROPHONE")` im Stil des `APPS`-Headers (`KIND_TEXT_PX` = `10.5 px`, `FontWeight::BOLD`, `readable(palette.primary, palette)`).
- **Slider:** `volume_slider` aus `panel_fx` mit `sound = output_sound(Kind::Volume, true, true, window, cx)` für Ausgabe bzw. `sound.filter(|_| !mic)` – genau wie das Stock-Sidebar-Widget auf `v0.73.0`. `sound` muss wegen des `&mut App`-Zugriffs **vor** `let s = &hub(cx).read(cx).audio;` berechnet werden (Borrow-Checker!).
- **App-Zeilen (`router_apps`):**
  - `RowCx` auf `v0.73.0` hat `outputs: &out_list` mit Typ **`&[&Device]`** (`visible_outputs` liefert `Vec<&Device>`, versteckte Geräte aus `cfg.audio` herausgefiltert).
  - Filter `!is_effect(g)`, Sortierung `app_rows.sort_by_key(|g| g.corked)` (spielende oben, pausierte unten).
  - Vorhandene Helfer aus `apps.rs`: `shown_volume`, `percent`, `mute_pill`, `app_slider` (respektiert `all_muted` und `limit(cx)`).
  - Chips nur bei mehr als einem sichtbaren Ausgabegerät (`outputs.len() > 1`).
- **Chips (`out_chip`, `short_out_label`):**
  - Kurzlabel-Priorität: `[audio.device_labels]` aus `config.toml` → bei HDMI/DP `"..."` aus `[Modell]` → `"HDMI <Modell>"` → sonst erste 2 Wörter nach Entfernen von `Analog Stereo`, `Digital Stereo`, `Stereo`, `Analog`, `Digital`, `USB`.
  - Klick: `send(cx, AudioCommand::MoveStreams(indices.clone(), target.clone()))` – unverändert in `mandara-services` vorhanden.
- **Darstellung:** Horizontale Reihen nutzen `.row()` (Mandaras RTL-kompatibler `Bidi`-Helfer wie im restlichen `audio.rs` auf `v0.73.0`), vertikale Spalten `.flex().flex_col()`.
- **Übersetzungen:** Weiterhin nur bereits vorhandene Schlüssel (`Per-app output`, `Send apps to their own output`, `OUTPUT`, `MICROPHONE`, `APPS`, `Paused`, `Output`) → keine Änderungen an `locales/*.toml`, `every_key_is_translated` bleibt grün.

### Dateitabelle

| Datei | Änderung gegenüber `v0.73.0` |
|---|---|
| `crates/mandara-ui/src/plugins/audio/audio_router.rs` | **Neu** (~230 Zeilen): komplettes Widget, als Kindmodul `pub mod audio_router;` unter `audio` eingebunden (`use super::*`). |
| `crates/mandara-ui/src/plugins/audio.rs` | **Nur 2 Zeilen:** `pub mod audio_router;` und `audio_router::register(r);`. Rest ist 1:1 Upstream `v0.73.0`. |
| `crates/mandara-ui/src/sidebar_tabs.rs` | `"audio-router"` in `SIDEBAR_WIDGETS` und `("plugins/audio/audio_router.rs", crate::plugins::audio::audio_router::ID)` in `CARD_SOURCES` (Upstream-Einträge wie `picture-puzzle`, `number-slide`, `minesweeper` bleiben erhalten). |
| `crates/mandara-ui/src/plugins/lifecycle.rs` | `"audio-router"` in Testliste `ON_BY_DEFAULT` (zwischen `"audio"` und `"automations"`). |
| `crates/mandara-ui/tests/startup_budget.rs` | `BUILTIN_PLUGIN_COUNT` von `111` auf **`112`**; `OPT_IN_PLUGIN_COUNT` bleibt **`57`**. |
| `CHANGELOG.md` | Block unter `## Unreleased` (alle Upstream-Release-Sektionen von `v0.73.0` 1:1 unverändert darunter). |
| `docs/README.md`, `docs/sidebar-and-notifications.md` | Verlinkung auf diese Anleitung. |
| `CUSTOM-BUILD.md` (Repo-Root) | Kurze deutsche Einstiegsseite. |

### Warum `docs/plugins.md` und die öffentlichen Zähler bei 111 bleiben

Die Store-/Website-Tests in `xtask` (`count_drift_tests.rs`, `pages_tests.rs`, `pages_picker_tests.rs`) prüfen exakte Übereinstimmung zwischen `docs/plugins.md` (auf `v0.73.0`: 111 Zeilen / 57 Opt-in), `assets/catalog.json`, eingebettetem Cover-Artwork und den HTML-/Text-Zählern. `audio-router` hat bewusst kein Store-Cover und ist nur eine lokale Zusatzkarte – deshalb steht es nicht in `docs/plugins.md` oder `catalog.json`. Die technischen Registry-Tests (`startup_budget`, `lifecycle`, `sidebar_tabs`) prüfen dafür exakt die 112 registrierten eingebauten Manifeste.

---

## 5. Bauen, Testen, Installieren

### Tests

```bash
cargo check -p mandara-ui
cargo test -p mandara-ui --lib sidebar_tabs
cargo test -p mandara-ui --lib plugins::lifecycle
cargo test -p mandara-ui --test no_hardcoded
cargo test -p mandara-ui --test startup_budget
cargo test -p mandara-i18n --lib every_key_is_translated
cargo test -p mandara-version --lib
cargo test -p mandara-studio settings_audit
cargo test -p xtask --bin xtask count_drift
cargo test -p xtask --bin xtask pages
```

### Shell und Companions bauen und atomar installieren

Die Shell prüft bei den Companions (`mandara-agent`, `mandara-wallgen`) über `--companion-info`
auf **exakte Gleichheit der Versionszeichenkette** mit der Shell. Auf einem Custom-Build meldet
`mandara-version` `0.73.1-dev` – ein `mandara companion install agent` lädt dagegen von GitHub und
findet für `0.73.1-dev` dort kein Release. Deshalb **immer Shell und beide Companions gemeinsam
aus demselben sauberen Checkout bauen** und zusammen atomar ersetzen (unter demselben
Verzeichnis-`flock` auf `~/.local/bin`, den auch Mandaras Installer nimmt):

```bash
cd ~/Projects/mandara-sidebar
# Arbeitsbaum sollte sauber sein, damit --version kein "-dirty" meldet
cargo build --profile fast -p mandara-app -p mandara-agent -p mandara-wallgen

# Vorversionen sichern (einmalig pro Basisversion)
cp -a ~/.local/bin/mandara ~/.local/bin/mandara-custom-0.61.1   # nur solange sie noch 0.61.1 ist
mkdir -p ~/.local/share/mandara/backup-0.61.1
cp -a ~/.local/bin/mandara-agent ~/.local/bin/mandara-wallgen ~/.local/share/mandara/backup-0.61.1/

# Atomar per Temp-Datei + os.replace ersetzen, gemeinsam unter dem Verzeichnis-flock (wie Mandaras eigener Installer):
python3 - <<'EOF'
import os, fcntl, shutil
d = os.path.expanduser("~/.local/bin")
src_dir = os.path.expanduser("~/Projects/mandara-sidebar/target/fast")
fd = os.open(d, os.O_RDONLY)
fcntl.flock(fd, fcntl.LOCK_EX)
try:
    for name in ("mandara", "mandara-agent", "mandara-wallgen"):
        tmp = os.path.join(d, f".{name}.new")
        shutil.copyfile(os.path.join(src_dir, name), tmp)
        os.chmod(tmp, 0o755)
        os.replace(tmp, os.path.join(d, name))
finally:
    fcntl.flock(fd, fcntl.LOCK_UN)
    os.close(fd)
EOF

mandara --version       # Basis-Tag-Info + Commit-SHA des sauberen Builds, kein "-dirty" (Label 0.73.1-dev)
./target/fast/mandara-agent --companion-info   # muss "version":"0.73.1-dev" melden
./target/fast/mandara-wallgen --companion-info
mandara msg restart     # max. 2 Neustarts pro 60 s; PipeWire-Audio anderer Apps läuft weiter
sleep 8
mandara companion list  # agent und wallgen ohne Update-/Versionswarnung

mandara msg plugins list | jq '.[] | select(.id == "audio" or .id == "audio-router")'
mandara msg sidebar tab list
```

Kurzer Live-Pixel-Check ohne Pinnen (`float`-Modus, Sitzung muss **entsperrt** sein – im gesperrten Zustand blockiert `ext-session-lock` Screencopy und `grim` läuft in den Timeout):

```bash
mandara msg sidebar tab open new-tab
sleep 1.5
timeout 10 grim -g "0,0 392x1440" /tmp/opencode/check_audio.png
mandara msg sidebar tab open overview
sleep 1.5
timeout 10 grim -g "0,0 392x1440" /tmp/opencode/check_overview.png
mandara msg sidebar close
```

---

## 6. Rollback und Update-Fallen

### A) Nur das neue Widget ausblenden (Binary behalten)

```bash
mandara msg sidebar tab widget remove new-tab audio-router
mandara msg plugins disable audio-router
# Rückgängig:
mandara msg plugins enable audio-router
mandara msg sidebar tab widget add new-tab audio-router
```

### B) Zurück zum vorigen Custom-Build (0.61.1 + `audio-router`)

Dessen Binary wurde vor dem Upgrade unter **`~/.local/bin/mandara-custom-0.61.1`** gesichert.
Da `0.61.1` auch Companions der Version `0.61.1` erwartet, müssen die gesicherten 0.61.1-Companions
aus `~/.local/share/mandara/backup-0.61.1/` mit zurückgespielt werden (sonst sperrt die 0.61.1-Shell
die `0.73.1-dev`-Companions mit einer Update-Meldung):

```bash
python3 - <<'EOF'
import os, fcntl, shutil
home = os.path.expanduser("~")
d = os.path.join(home, ".local/bin")
bak = os.path.join(home, ".local/share/mandara/backup-0.61.1")
mapping = [
    (os.path.join(d, "mandara-custom-0.61.1"), "mandara"),
    (os.path.join(bak, "mandara-agent"), "mandara-agent"),
    (os.path.join(bak, "mandara-wallgen"), "mandara-wallgen"),
]
fd = os.open(d, os.O_RDONLY)
fcntl.flock(fd, fcntl.LOCK_EX)
try:
    for src, name in mapping:
        tmp = os.path.join(d, f".{name}.restore")
        shutil.copyfile(src, tmp)
        shutil.copymode(src, tmp)
        os.replace(tmp, os.path.join(d, name))
finally:
    fcntl.flock(fd, fcntl.LOCK_UN)
    os.close(fd)
EOF
mandara msg restart
sleep 6
mandara companion list
```

### C) Zurück zum offiziellen Upstream-Binary

- Unverändertes 0.61.1-Original: `~/.local/bin/mandara-stock-0.61.1` (niemals überschreiben).
- Aktuelles offizielles Release (z. B. `0.73.0`): über Studio → About oder `mandara update apply` installieren.

```bash
# 0.61.1-Stock + passende 0.61.1-Companions (aus backup-0.61.1) gemeinsam atomar zurückspielen:
python3 - <<'EOF'
import os, fcntl, shutil
home = os.path.expanduser("~")
d = os.path.join(home, ".local/bin")
bak = os.path.join(home, ".local/share/mandara/backup-0.61.1")
mapping = [
    (os.path.join(d, "mandara-stock-0.61.1"), "mandara"),
    (os.path.join(bak, "mandara-agent"), "mandara-agent"),
    (os.path.join(bak, "mandara-wallgen"), "mandara-wallgen"),
]
fd = os.open(d, os.O_RDONLY)
fcntl.flock(fd, fcntl.LOCK_EX)
try:
    for src, name in mapping:
        tmp = os.path.join(d, f".{name}.restore")
        shutil.copyfile(src, tmp)
        shutil.copymode(src, tmp)
        os.replace(tmp, os.path.join(d, name))
finally:
    fcntl.flock(fd, fcntl.LOCK_UN)
    os.close(fd)
EOF
mandara msg restart
sleep 6
# Danach ist audio-router nicht mehr in der Binary; Tab auf Stock oder leer setzen:
mandara msg sidebar tab widget add new-tab audio

# Falls auf ein offizielles GitHub-Release (statt 0.61.1) zurückgerollt wird, passen die lokal
# gebauten Companions (0.73.1-dev) nicht mehr – dann offizielle Companions nachinstallieren:
# mandara companion install agent
# mandara companion install wallgen
```

Hinweis beim Downgrade einer neuen Config: Eine von `0.73.0` einmal gespeicherte `config.toml` enthält neue Felder – ältere Versionen ignorieren fremde Schlüssel meist, können sie aber beim nächsten Speichern aus `config.toml` entfernen. Vorher einmal `config.toml` sichern (`cp ~/.config/mandara/config.toml /tmp/`).

### D) Warnung vor Updates auf dem Custom-Build

- `[updates] self_check = true` prüft alle 6 Stunden und benachrichtigt nur – installiert **nicht** automatisch.
- Der Updater lädt immer vom Original-Repo `theHamdiz/mandara` (nicht vom Fork `SilentNille/mandara`). **`mandara update apply` oder Studio → About → Update installieren überschreibt `~/.local/bin/mandara`** und entfernt dabei `audio-router`.

---

## 7. Auf eine neue Upstream-Version portieren

Unser gesamter Umbau ist ein einzelner Code-Commit auf einem sauberen Upstream-Tag (das Tag
`custom-audio-router-v0.73.0` zeigt bewusst genau auf diesen Code-Commit; reine Doku-/Screenshot-Commits
liegen auf dem Branch dahinter und gehören nicht in den Cherry-pick):

```bash
cd ~/Projects/mandara-sidebar
git fetch --no-tags https://github.com/theHamdiz/mandara.git refs/tags/v0.74.0:refs/tags/v0.74.0
git switch -c custom/audio-router-v0.74.0 v0.74.0
git cherry-pick custom-audio-router-v0.73.0^{commit}
```

Konflikte erfahrungsgemäß nur in diesen Stellen:

1. `sidebar_tabs.rs`: `SIDEBAR_WIDGETS` (Upstream-Neuzugänge übernehmen + `"audio-router"` behalten), `CARD_SOURCES` prüfen.
2. `lifecycle.rs`: `ON_BY_DEFAULT` (`"audio-router"` neben `"audio"` behalten).
3. `startup_budget.rs`: `BUILTIN_PLUGIN_COUNT` = **aktuelle Upstream-Zahl + 1** (auf `v0.73.0` war Upstream `111` → wir `112`), `OPT_IN_PLUGIN_COUNT` **unverändert** übernehmen (unser Plugin ist default-on).
4. `CHANGELOG.md`: am saubersten `git show <neuer-tag>:CHANGELOG.md` nehmen und unseren `## Unreleased`-Block direkt darunter setzen (vermeidet doppelte/verlorene Release-Blöcke).
5. `audio/audio_router.rs`: Signaturen gegen `audio.rs`/`apps.rs`/`panel_fx.rs` prüfen (auf 0.73 waren das `volume_slider` mit `sound`, `RowCx.outputs: &out_list` mit `&[&Device]` und `&mut App` vor `&hub(cx)`-Borrows).

Danach Tests (Abschnitt 5) laufen lassen, neu bauen, atomar installieren und Tag setzen (`git tag -a custom-audio-router-v0.74.0 -m "..."`).
