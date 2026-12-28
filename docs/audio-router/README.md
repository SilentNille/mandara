# Ausgabe pro App (`audio-router`) – eigene Sidebar-Audiokarte

> **Lokaler Custom-Build von Mandara** (Basis: Upstream-Tag `v0.61.1`, Commit `4c110d4e2e10`).
> Diese Datei dokumentiert, warum es dieses zusätzliche Widget gibt, wie es aufgebaut ist,
> wie es gebaut, getestet, zurückgerollt und auf neue Mandara-Versionen portiert wird.

| Eckdaten | Wert |
|---|---|
| **Anzeigename** | „Ausgabe pro App“ (englisch im Katalog: `Per-app output`) |
| **Plugin-ID** | `audio-router` |
| **Art** | Reine Sidebar-Karte (`zone: None`, `bar: None`, `panel: None`) – kein Bar-Icon, kein separates Sound-Panel |
| **Standardstatus** | Standardmäßig aktiviert (`enabled_by_default: true`), erscheint nur dort, wo es auf einem Tab platziert ist |
| **Git-Branch** | `custom/audio-router` |
| **Git-Tag** | `custom-audio-router-v0.61.1` (annotierter Tag, beginnt bewusst nicht mit `v`, damit Release-Skripte ihn nie als Upstream-Release lesen) |
| **Commit nachschlagen** | `git rev-parse custom-audio-router-v0.61.1` bzw. `git show custom-audio-router-v0.61.1` (der SHA steht bewusst nicht fest im Text, da er sonst von seinem eigenen Inhalt abhinge) |
| **Original-Binary (Rollback)** | `~/.local/bin/mandara-stock-0.61.1` |
| **Quellbaum** | `~/Projects/mandara-sidebar` |

---

## 1. Zweck und Abgrenzung: Zwei getrennte Audio-Widgets

Auf Wunsch existieren jetzt **zwei voneinander unabhängige Audio-Karten** für die Sidebar:

1. **`audio` – das originale Widget („Audio“)**
   - Ist im Quelltext **exakt wieder der Original-Stand aus `v0.61.1`** (Beweis: `git diff v0.61.1 -- crates/mandara-ui/src/plugins/audio.rs` zeigt nur die zwei Zeilen für das Einhängen des neuen Moduls).
   - Zeigt Ausgabe-/Mikrofonregler ohne `AUSGABE`/`MIKROFON`-Labels, darunter bis zu **3 laufende** Apps (pausierte ausgeblendet) mit kompaktem Regler, **keine Ausgabe-Chips**.
   - Klick auf das normale Bar-Audio-Icon öffnet weiterhin das gewohnte originale Sound-Panel.

2. **`audio-router` – das neue Widget („Ausgabe pro App“)**
   - Existiert **nur als Sidebar-Karte** (kein eigenes Bar-Icon, kein eigenes Panel).
   - Beschriftete Geräteregler **`AUSGABE`** und **`MIKROFON`** (mit Geräte-Auswahldropdown).
   - Abschnitt **`APPS`** mit **allen** App-Streams (nicht nur laufenden):
     - laufende Apps oben in voller Deckkraft,
     - pausierte Apps (`corked`) unten und abgedimmt (`opacity = 0.65`), Untertitel `Paused · <Ausgabe>`,
     - je App: Icon, Name, aktueller Ausgabe-Kurzname, Prozentanzeige, Mute-Pill, Lautstärkeregler,
     - **direkte Ausgabe-Chips** (hier: *Corsair VOID*, *Built-in Audio*, *HDMI 27E6QCA*) für Ein-Klick-Routing.
   - Ein Klick auf einen Chip verschiebt **alle aktiven Streams dieser App** direkt auf das gewählte Gerät (`AudioCommand::MoveStreams(indices, target)`), ohne das Standardgerät des Systems zu ändern und ohne andere Apps mitzureißen.

### Warum ein nativer Einbau statt eines WASM-Plugins?

Zwei harte Grenzen von Mandara `v0.61.1` schließen ein reines Drittanbieter-Plugin aus:

- Die Sandbox-Kommando-Allowlist von WASM-Plugins lässt kein beliebiges `audio stream output` bzw. direktes `MoveStreams` pro Stream-Index zu.
- Eingebaute Sidebar-Karten können von außen nicht ersetzt oder erweitert werden; Tabs referenzieren **Plugin-IDs**. Um altes und neues Widget gleichzeitig auf verschiedenen Tabs anbieten zu können, braucht das neue Widget eine **eigene Plugin-ID** (`audio-router`), während `audio` unangetastet bleibt.

---

## 2. Screenshots (Live-Aufnahmen vom System)

### Vergleich nebeneinander

![Vergleich: Tab 1 Overview mit altem Audio-Widget vs. Tab 2 Audio mit neuem Ausgabe-pro-App-Widget](screenshots/widget-comparison.png)

*Aufnahmebedingungen (bewusst reproduzierbar und lautlos gewählt):* Für das Foto lief kurz ein **stiller Test-Stream** (`Demo Player`, WAV mit reinen digitalen Nullen) auf der Corsair VOID (`sink=63`), damit man sieht, wie eine laufende App oben steht und ihr aktiver Chip hell markiert ist. Gleichzeitig waren **Spotify** und **Sonora** pausiert – beide erscheinen im neuen Widget unten abgedimmt auf *Built-in Audio* (`sink=68`), während das alte Widget nur den einen laufenden Stream zeigt. Der Test-Stream wurde direkt nach der Aufnahme wieder beendet.

### Einzelansichten

| Altes Widget auf Tab `Overview` | Neues Widget auf Tab `Audio` (komplette Sidebar-Spalte) | Nur die neue Karte im Detail |
|---|---|---|
| ![Stock-Audio-Karte](screenshots/stock-audio-card.png) | ![Audio-Tab mit Karte](screenshots/audio-tab-sidebar.png) | ![Neue Karte im Detail](screenshots/audio-router-card.png) |

---

## 3. Belegung der Sidebar-Tabs (Ist-Zustand)

Abgefragt mit `mandara msg sidebar tab list`:

- **Tab 1 – `overview`** („Overview“, Icon `grid`):
  `["quick-settings", "weather", "media", "audio", "resources"]`
  → **altes** Widget `audio` an Position 4 (unverändert).
- **Tab 2 – `new-tab`** (Name `Audio`, Icon `headphones`):
  `["audio-router"]`
  → **nur das neue** Widget.

Beide Karten lassen sich zusätzlich im Studio-Widget-Picker finden („Ausgabe pro App“ landet dort in der Sammelgruppe *More*, da bewusst kein Store-Artwork/Cover für eine reine Zusatzkarte angelegt wurde). Das Platzieren einer Karte schaltet ihr Plugin automatisch ein (`turn_on` in `sidebar_tabs.rs`).

### Tab-Belegung per CLI prüfen oder wiederherstellen

```bash
# Ist-Zustand anzeigen
mandara msg sidebar tab list | jq '.tabs[] | {id, name, icon, widgets}'

# Falls nötig, Zielzustand wiederherstellen:
# Altes Widget sicher auf Overview (falls fehlend)
mandara msg sidebar tab widget add overview audio

# Zweiten Tab anlegen bzw. sicherstellen, dass er nur audio-router enthält
# (falls new-tab noch nicht existiert:)
mandara msg sidebar tab add Audio --icon headphones
mandara msg sidebar tab rename new-tab Audio        # falls Name abweicht
mandara msg sidebar tab icon new-tab headphones
mandara msg sidebar tab widget add new-tab audio-router
mandara msg sidebar tab widget remove new-tab audio
```

Alle Tabs teilen sich denselben prozessweiten PipeWire-App-Beobachter (`AppsTap::shared()` als Thread-Singleton). Auch wenn beide Karten gleichzeitig sichtbar sind, läuft nur ein Server-Watcher. Alle Element-IDs des neuen Widgets sind eindeutig vom Stock-Widget getrennt:

- Gerätedropdowns: `router-out-device` / `router-in-device` (Stock: `side-out-device` / `side-in-device`)
- Regler: `router-side-out` / `router-side-in` (Stock: `side-out` / `side-in`)
- App-Reglerpräfix: `router-app` (Stock: eigener Prefix)
- Chips: `router-chip-<app-key>-<sink-index>`

---

## 4. Technische Umsetzung im Detail

### Verhalten und Darstellung der neuen Karte

- **Gerätezeilen** (`row` mit `kind`-Parameter):
  - `t("OUTPUT")` → Deutsch **AUSGABE** über dem Ausgaberegler (`AudioCommand::SetVolume`).
  - `t("MICROPHONE")` → Deutsch **MIKROFON** über dem Mikrofonregler (`AudioCommand::SetMicVolume`).
  - Label-Stil wie der vorhandene `APPS`-Header: `KIND_TEXT_PX` (`10.5 px`), `FontWeight::BOLD`, Farbe `readable(palette.primary, palette)`, Abstand `SIDEBAR_KIND_GAP_PX = 2.0`.
- **App-Liste** (`router_apps`):
  - Filter: `!is_effect(g)` (keine PipeWire-Effekt-/Filter-Streams).
  - Sortierung: `app_rows.sort_by_key(|g| g.corked)` → `false` (spielt) vor `true` (pausiert).
  - Untertitel unter dem App-Namen: Kurzlabel des aktuellen `g.sink` aus den sichtbaren Ausgabegeräten (sofern bekannt), bei pausierten Apps `"Paused · <Label>"`.
  - Regler und Werte nutzen die vorhandenen Bausteine aus `apps.rs`: `shown_volume`, `apps::percent`, `apps::mute_pill`, `apps::app_slider` (respektiert damit auch das globale Stummschalten `all_muted` und das Lautstärkelimit `limit(cx)`).
  - Chips werden nur gezeigt, wenn mehr als **ein** sichtbares Ausgabegerät existiert (`visible_outputs`, also unter Berücksichtigung ausgeblendeter Geräte).
- **Ausgabe-Chips** (`out_chip`, `short_out_label`):
  - Kurzlabel-Regeln in Reihenfolge:
    1. Eigener Eintrag aus `[audio.device_labels]` in `config.toml` hat immer Vorrang.
    2. Bei HDMI/DisplayPort mit Modell in eckigen Klammern (`"... [27E6QCA]"`) → `"HDMI 27E6QCA"`.
    3. Sonst Entfernung von Füllwörtern (`Analog Stereo`, `Digital Stereo`, `Stereo`, `Analog`, `Digital`, `USB`) und Klammerzusätzen, erste zwei Wörter (`"Corsair VOID ELITE USB Gaming Headset Analog Stereo"` → **`Corsair VOID`**; `"Built-in Audio Analog Stereo"` → **`Built-in Audio`**).
  - Farben:
    - Aktiv: `primary` mit Alpha `0.24` (Hover `0.32`), Text `readable(palette.primary)`, fett.
    - Inaktiv: `on_surface_variant` mit Alpha `0.08` (Hover `0.16`).
    - Bei pausierter App skaliert die Zeilen-Deckkraft (`0.65`) auch die Chips mit.
  - Klick-Aktion: `send(cx, AudioCommand::MoveStreams(indices, target_name))` mit `indices = g.indices.clone()` – direkter PipeWire/PulseAudio-Umzug aller Streams der App.
- **Lebenszyklus & Speicher:**
  - Registrierung über `r.register(PluginManifest::builtin(ID, tk("Per-app output"), tk("Send apps to their own output"), None), ...)` und `r.sidebar_card(ID, mandara_plugins::CardRelease::Views)` (gibt View-Ressourcen frei, wenn die Karte nach dem Schließen der Sidebar nicht mehr gezeichnet wird).
  - Eigener `device_picker::State` pro Karteninstanz (`RefCell`), Dropdown schließt automatisch, wenn die Sidebar auf dem Monitor nicht mehr sichtbar ist (Beobachter auf `crate::state::shell`).
  - Keine `plugins.setting(...)`-Aufrufe → nichts, was in Studio einstellbar wäre und vom Einstellungs-Audit vermisst würde.
- **Übersetzungen ohne neue Katalogeinträge:**
  - Manifest: `tk("Per-app output")` („Ausgabe pro App“) und `tk("Send apps to their own output")`.
  - Oberfläche: `t("OUTPUT")`, `t("MICROPHONE")`, `t("APPS")`, `t("Paused")`, `t("Output")`.
  - Alle Schlüssel existieren bereits in allen vorhandenen Sprachkatalogen → `every_key_is_translated` bleibt grün, `locales/*.toml` und `keys.txt` bleiben unverändert.

### Geänderte und neue Dateien

| Datei | Änderung gegenüber `v0.61.1` |
|---|---|
| [`crates/mandara-ui/src/plugins/audio/audio_router.rs`](../../crates/mandara-ui/src/plugins/audio/audio_router.rs) | **Neu** (~235 Zeilen): komplettes Widget inkl. `register(r)`, `out_chip`, `short_out_label`, `router_apps`. Als Kindmodul `pub mod audio_router;` unter `audio` eingebunden und nutzt `use super::*` für private Helfer und Konstanten des Audio-Moduls (`is_effect`, `visible_outputs`, `limit`, `shown_volume`, `device_name`, `player_level`, `volume_icon`, `volume_text`, `send`, `write`, `big_slider`, `card`, `redraw_in`, `RowCx`, `AppsTap`, `domain_view_observing`, …). |
| [`crates/mandara-ui/src/plugins/audio.rs`](../../crates/mandara-ui/src/plugins/audio.rs) | **Nur 2 Zeilen hinzugefügt:** `pub mod audio_router;` und `audio_router::register(r);`. Der gesamte Rest (Bar, Sound-Panel, Stock-Sidebar) ist identisch zu `v0.61.1`. |
| [`crates/mandara-ui/src/sidebar_tabs.rs`](../../crates/mandara-ui/src/sidebar_tabs.rs) | `"audio-router"` in `SIDEBAR_WIDGETS` (notwendig für `offers_card`, Studio-Picker, `sidebar tab widget add`) und Paar `("plugins/audio/audio_router.rs", crate::plugins::audio::audio_router::ID)` in der Testliste `CARD_SOURCES`. |
| [`crates/mandara-ui/src/plugins/lifecycle.rs`](../../crates/mandara-ui/src/plugins/lifecycle.rs) | `"audio-router"` in der Test-Erwartungsliste `ON_BY_DEFAULT` ergänzt (alphabetisch zwischen `audio` und `bluetooth`). |
| [`crates/mandara-ui/tests/startup_budget.rs`](../../crates/mandara-ui/tests/startup_budget.rs) | `BUILTIN_PLUGIN_COUNT` von `101` auf `102` erhöht. `OPT_IN_PLUGIN_COUNT` bleibt `53`. |
| `CHANGELOG.md` | Eintrag unter `## Unreleased` (mit Kurzbeschreibung und Abschnitt `### New` nach dem strengen Parser-Format). |
| `docs/README.md`, `docs/sidebar-and-notifications.md` | Verlinkung auf diese Anleitung. |
| `CUSTOM-BUILD.md` (Repo-Root) | Kurze Einstiegsseite auf Deutsch mit Verweis hierher. |

### Bewusste Ausnahme: Warum `docs/plugins.md` und die „101“-Texte nicht geändert wurden

Die offiziellen Marketing-/Store-Tests in `xtask` (`count_drift_tests.rs`, `pages_tests.rs`, `pages_picker_tests.rs`) verlangen eine **1:1-Gleichheit** zwischen:

- der Tabelle in `docs/plugins.md` (fest auf `101` Zeilen und `53` Opt-in geprüft),
- `assets/catalog.json` + eingebettetem Cover-Artwork (`assets/plugins/<id>/cover.png`, `icon.png` 256×256 usw.),
- der HTML-Plugin-„Shelf“ auf der Webseite (`index.html`) und Zählsätzen in `README.md`, `AGENTS.md`, `llms.txt`, `CITATION.cff`.

`audio-router` ist eine lokale, reine Sidebar-Zusatzkarte **ohne eigenes Store-Cover** und soll die offizielle Store-Präsentation nicht aufblähen. Deshalb bleiben `docs/plugins.md` und die Website-Zähler bei 101, während die technisch echten Registry-Tests (`startup_budget`, `lifecycle`, `sidebar_tabs::every_built_in_card_is_offered`, `every_card_declares_how_it_releases`) die 102 registrierten Manifeste korrekt abprüfen. In den von `count_drift_tests` gescannten Top-Level-`docs/*.md` steht daher auch bewusst kein Satz der Form „102 built-in plugins“.

---

## 5. Bauen, Testen, Installieren

### Voraussetzungen

- Repo-Klon unter `~/Projects/mandara-sidebar` (Upstreams `Cargo.lock` bleibt unverändert).
- Rust-Toolchain und Systembibliotheken wie für einen normalen Mandara-Build (siehe [`docs/building.md`](../building.md)). Auf dem System wurde `cargo build --profile fast -p mandara-app` erfolgreich durchgeführt (erster Kalt-Build ca. 7 Minuten).

### Tests, die für diesen Stand grün sind

```bash
# Kompilieren ohne Warnungen (Warnings sind hier Fehler, -D warnings)
cargo check -p mandara-ui

# Sidebar-Karten-Liste, Studio-Picker, CardRelease-Deklaration
cargo test -p mandara-ui --lib sidebar_tabs

# Default-Plugin-Listen (ON_BY_DEFAULT / OPT_IN)
cargo test -p mandara-ui --lib plugins::lifecycle

# Verbotene hartcodierte Farben/Maße-Strings-Prüfung
cargo test -p mandara-ui --test no_hardcoded

# Registrierungs-Budget und BUILTIN_PLUGIN_COUNT = 102
cargo test -p mandara-ui --test startup_budget

# Alle t()/tk()-Schlüssel in allen Sprachkatalogen vorhanden
cargo test -p mandara-i18n --lib every_key_is_translated

# Changelog-Parser (strenge Abschnittsnamen und Summary-Pflicht)
cargo test -p mandara-version --lib

# Studio-Einstellungsaudit (keine versteckten plugin.settings-Zugriffe)
cargo test -p mandara-studio settings_audit

# Öffentliche Zahlen / Plugin-Tabelle / Store-Konsistenz (xtask ist eine Binary-Crate)
cargo test -p xtask --bin xtask count_drift
cargo test -p xtask --bin xtask pages
```

### Binary bauen und atomar installieren

Wichtig ist die **atomare** Ersetzung (`mv` innerhalb desselben Dateisystems): Ein direktes Überschreiben von `~/.local/bin/mandara` per `cp` scheitert, solange die Datei vom laufenden Prozess gemappt ist (`ETXTBSY`) oder beschädigt die laufende Binärdatei.

```bash
cd ~/Projects/mandara-sidebar
cargo build --profile fast -p mandara-app

cp target/fast/mandara ~/.local/bin/.mandara-new
chmod 755 ~/.local/bin/.mandara-new
mv -f ~/.local/bin/.mandara-new ~/.local/bin/mandara

mandara --version     # zeigt Commit-SHA, content-Hash und kein "-dirty" (wenn Arbeitsbaum sauber)
mandara msg restart   # max. 2 Neustarts pro 60 s (Rate-Limit des Supervisors)
sleep 8               # Shell braucht ~8 s bis "restarting": false

# Prüfen, dass beide Plugins registriert und aktiv sind
mandara msg plugins list | jq '.[] | select(.id == "audio" or .id == "audio-router")'
mandara msg sidebar tab list
```

### Live-Verifikation ohne Störung des Desktops

Die Sidebar rendert im normalen `float`-Modus nur auf dem Monitor, auf dem sie geöffnet wird (und ein Vollbildspiel kann sie überdecken). Zum pixelgenauen Prüfen beider Tabs eignet sich das kurzzeitige Pinnen (zeigt sie auf allen Monitoren):

```bash
mandara msg sidebar pin on
mandara msg sidebar tab open overview
sleep 1.5
grim /tmp/opencode/check_overview.png

mandara msg sidebar tab open new-tab   # oder Name: Audio
sleep 1.5
grim /tmp/opencode/check_audio.png

# Zustand wiederherstellen
mandara msg sidebar pin off
mandara msg sidebar close
```

Erwartung per Pixelanalyse (Theme-abhängig für das dunkle Standardpalette-Schema):
- `check_audio.png`: Chip-Reihen unter jeder App (aktiver Chip z. B. RGB `(93,55,72)`, inaktiv `(53,39,60)`), Slider-Balken `(255,140,139)`, drei Abschnittslabels.
- `check_overview.png` an der Position der Stock-Audiokarte: keine Chip-Reihen, keine `AUSGABE`/`MIKROFON`-Kleinschriften.

Ein echter Routing-Klicktest wurde während der Entwicklung sowohl am laufenden Spiel-Stream (vorherige Version) als auch am neuen `audio-router`-Widget an einer pausierten App durchgeführt (`sink 68 → Chip-1-Klick → sink 63 → Chip-2-Klick → sink 68`), jeweils erfolgreich und ohne Fehler im Journal.

---

## 6. Rollback und Update-Fallen

### A) Nur das neue Widget ausblenden (Binary behalten)

Ohne die Binary anzufassen:

```bash
# Vom Audio-Tab entfernen (oder komplett deaktivieren)
mandara msg sidebar tab widget remove new-tab audio-router
mandara msg plugins disable audio-router
```

Zum Wiederaktivieren genügt:

```bash
mandara msg plugins enable audio-router
mandara msg sidebar tab widget add new-tab audio-router
```

### B) Komplett zurück auf das unveränderte Original-Mandara `0.61.1`

Das jungfräuliche Original-Binary liegt gesichert unter **`~/.local/bin/mandara-stock-0.61.1`**. (Nicht mit `mandara.old` verwechseln; das Original-Backup nicht überschreiben.)

```bash
cp -a ~/.local/bin/mandara-stock-0.61.1 ~/.local/bin/.mandara-restore
mv -f ~/.local/bin/.mandara-restore ~/.local/bin/mandara
mandara msg restart
sleep 8
mandara --version    # muss wieder 0.61.1 ohne content-Abweichung zeigen
```

Hinweis: Nach dem Rollback ist der Tab `new-tab` („Audio“) in `~/.config/mandara/config.toml` weiterhin auf das dann nicht mehr vorhandene Widget `audio-router` eingestellt. Mandara blendet Karten deaktivierter/fehlender Plugins sauber aus (`shown_cards`), der Tab ist dann bis auf ein paar leere Kartenabstände leer. Wer will, löscht oder befüllt ihn danach:

```bash
mandara msg sidebar tab remove new-tab
# oder:
mandara msg sidebar tab widget add new-tab audio
```

### C) Warnung vor automatischen / manuellen Updates

- `[updates] self_check = true` in `~/.config/mandara/config.toml` prüft im Hintergrund nur auf neue Versionen und benachrichtigt – es überschreibt nichts von selbst.
- **`mandara update apply`** oder **Studio → Über/Updates → Update installieren** lädt jedoch das offizielle Release und **überschreibt `~/.local/bin/mandara`** – unser Custom-Widget wäre dann in der laufenden Binary weg (der Git-Branch und die Quelldateien bleiben natürlich erhalten).
- Auch `mandara update` / Paket-Updates von `~/.local/bin` sollten nur bewusst nach einem Rebuild der Quellen erfolgen.

---

## 7. Auf eine neue Upstream-Version portieren (Rebase / Cherry-pick)

Der gesamte Umbau steckt in **einem einzigen Git-Commit** und berührt nur fünf bestehende Dateien (davon `audio.rs` mit nur zwei Zeilen). Dadurch lässt er sich sehr leicht auf einen neuen Upstream-Tag übertragen:

```bash
cd ~/Projects/mandara-sidebar

# 1. Neuen Upstream-Tag holen (Beispiel v0.62.0; Repo ist ein shallow/grafted Klon,
#    deshalb den Tag explizit holen)
git fetch --depth=1 origin tag v0.62.0

# 2. Neuen Arbeits-Branch auf Basis des neuen Tags anlegen
git switch -c custom/audio-router-v0.62.0 v0.62.0

# 3. Unseren einen Feature-Commit herüberholen (SHA oder Tag des alten Builds)
git cherry-pick custom-audio-router-v0.61.1
```

Falls es Konflikte gibt, sind nur diese Stellen relevant:

1. `audio.rs`: Zeile `pub mod audio_router;` und Aufruf `audio_router::register(r);` am Ende von `audio::register` wieder sicherstellen.
2. `sidebar_tabs.rs`: `"audio-router"` in `SIDEBAR_WIDGETS` und Zeile in `CARD_SOURCES`.
3. `lifecycle.rs`: `"audio-router"` in `ON_BY_DEFAULT` (Testmodul).
4. `startup_budget.rs`: `BUILTIN_PLUGIN_COUNT` an die neue Upstream-Zahl **+ 1** anpassen (nicht blind `102` lassen, falls Upstream inzwischen 102+ Plugins hat!).
5. `audio/audio_router.rs` selbst: Nur falls Upstream Signaturen in `audio.rs`/`apps.rs`/`device_picker.rs` geändert hat (z. B. `RowCx`, `device_picker::controls`, `app_slider`), die neuen Signaturen übernehmen. Danach Tests aus Abschnitt 5 laufen lassen.

Danach neu bauen und atomar installieren (Abschnitt 5). Optional den neuen Stand taggen (`git tag -a custom-audio-router-v0.62.0 -m "..."`), damit die alte Referenz für den vorherigen Rechner-/Versionsstand erhalten bleibt.
