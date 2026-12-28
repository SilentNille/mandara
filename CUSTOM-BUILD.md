# Custom-Build: „Ausgabe pro App“ (`audio-router`)

Dieser Checkout von Mandara (`v0.61.1`) enthält **ein zusätzliches, eigenes Sidebar-Widget** für Lautstärke und Ausgabegeräte pro App – inspiriert von *EarTrumpet* –, während das originale Audio-Widget unverändert erhalten bleibt.

## Kurzüberblick

- **Tab 1 (`overview`, „Overview“):** enthält das **originale Audio-Widget** `audio` (1:1 Original-Code von `v0.61.1`).
- **Tab 2 (`new-tab`, Name „Audio“, Icon `headphones`):** enthält **nur das neue Widget** `audio-router` („Ausgabe pro App“) mit:
  - beschrifteten Reglern **AUSGABE** und **MIKROFON** inkl. Gerätedropdown,
  - **allen** App-Streams (laufende oben, pausierte abgedimmt unten) mit Prozentzahl, Mute-Pill und Regler,
  - **Ausgabe-Chips** unter jeder App für direktes Routing per Einzelklick (ändert nicht den System-Standardausgang).
- Das neue Widget hat **kein Bar-Icon und kein eigenes Panel** – es existiert nur als Sidebar-Karte und ist unter seiner eigenen ID im Studio-Widget-Picker auswählbar.

![Vergleich der beiden Widgets](docs/audio-router/screenshots/widget-comparison.png)

## Nachvollziehbarkeit in Git

- **Branch:** `custom/audio-router`
- **Tag:** `custom-audio-router-v0.61.1` (annotiert)
- **Commit ansehen:** `git show custom-audio-router-v0.61.1 --stat` bzw. `git log custom/audio-router`

## Wichtige Dateien

- Ausführliche Dokumentation (Aufbau, Screenshots, Tests, Rebase-Anleitung):
  [`docs/audio-router/README.md`](docs/audio-router/README.md)
- Neuer Widget-Code:
  `crates/mandara-ui/src/plugins/audio/audio_router.rs`
- Original-Backup der installierten Binary (vor allen Änderungen):
  `~/.local/bin/mandara-stock-0.61.1`

## Wichtig: Updates überschreiben den Custom-Build

Bitte **kein** `mandara update apply` und **kein** Update über Studio installieren – das würde `~/.local/bin/mandara` wieder durch das offizielle Binary ohne dieses Widget ersetzen. Stattdessen auf den neuen Upstream-Tag rebasen/cherry-picken und selbst neu bauen (Anleitung in der ausführlichen Doku, Abschnitt 7).
