# Custom-Build: „Ausgabe pro App“ (`audio-router`)

Dieser Checkout von Mandara enthält **ein zusätzliches, eigenes Sidebar-Widget** für Lautstärke und Ausgabegeräte pro App – inspiriert von *EarTrumpet* –, während das originale Audio-Widget unverändert erhalten bleibt.

- **Aktive Basis:** Upstream-Release **`v0.73.0`** (`theHamdiz/mandara`)
- **Installierte Versionsausgabe:** `mandara --version` meldet `0.73.1-dev` mit Commit `13d27e33479b` (kein `-dirty`) – `mandara-version` setzt das Label `0.73.1-dev`, weil der Content-Hash durch unseren Zusatz vom Tag `v0.73.0` abweicht. Studio und Greeter sind in dieser Binary direkt enthalten.
- **Companions:** `mandara-agent` und `mandara-wallgen` sind aus demselben Checkout passend auf `0.73.1-dev` gebaut und installiert (Versionsprüfung der Shell schlägt sonst fehl).
- **Branch:** `custom/audio-router-v0.73.0`
- **Tag:** `custom-audio-router-v0.73.0` (annotiert, zeigt auf den reinen Feature-Code-Commit `13d27e33`)
- **Vorversion (weiterhin im Repo erhalten):** Branch `custom/audio-router` / Tag `custom-audio-router-v0.61.1` auf Basis `v0.61.1`

## Kurzüberblick

- **Tab 1 (`overview`, „Overview“):** enthält das **originale Audio-Widget** `audio` (1:1 Upstream-Code).
- **Tab 2 (`new-tab`, Name „Audio“, Icon `headphones`):** enthält **nur das neue Widget** `audio-router` („Ausgabe pro App“) mit:
  - beschrifteten Reglern für Ausgabe und Mikrofon (`OUTPUT` / `MICROPHONE`, auf Deutsch `AUSGABE` / `MIKROFON`),
  - **allen** App-Streams (laufende oben, pausierte abgedimmt unten) mit Prozentzahl, Mute-Pill und Regler,
  - **Ausgabe-Chips** unter jeder App für direktes Routing per Einzelklick (ändert nicht den System-Standardausgang).
- Das neue Widget hat **kein Bar-Icon und kein eigenes Panel** – es existiert nur als Sidebar-Karte.

![Vergleich der beiden Widgets](docs/audio-router/screenshots/widget-comparison.png)

## Wichtige Dateien

- Ausführliche Dokumentation (Aufbau, Screenshots, Tests, Rebase-Anleitung):
  [`docs/audio-router/README.md`](docs/audio-router/README.md)
- Neuer Widget-Code:
  `crates/mandara-ui/src/plugins/audio/audio_router.rs`
- Sicherungs-Binaries (Rollback auf 0.61.1 immer zusammen mit den passenden Companions, Anleitung in der ausführlichen Doku, Abschnitt 6):
  - Stock 0.61.1: `~/.local/bin/mandara-stock-0.61.1`
  - Voriger Custom-Build 0.61.1: `~/.local/bin/mandara-custom-0.61.1`
  - Companions 0.61.1 (`mandara-agent`, `mandara-wallgen`): `~/.local/share/mandara/backup-0.61.1/`

## Wichtig: Updates überschreiben den Custom-Build

Mandara benachrichtigt zwar automatisch über neue Releases (`self_check = true`), installiert aber nichts von selbst. **Bitte kein `mandara update apply` und kein Update über Studio installieren** – das lädt das Original-Release von `theHamdiz/mandara` und ersetzt `~/.local/bin/mandara` ohne dieses Widget. Stattdessen auf den neuen Upstream-Tag cherry-picken und selbst neu bauen (Anleitung in der ausführlichen Doku, Abschnitt 7).
