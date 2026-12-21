# Changelog

## Unreleased

### Added

- Add persistent store and CLI over the component model (2026-12-06, `5a5b82d`)

### Fixed

- enforce #![forbid(unsafe_code)] in bin and replace dummy test with AAA test (2026-12-19, `57f0a13`)

### Changed

- declare orphaned alsa module (kernel-interface access (/proc/asound + amixer/aplay backends)) (2026-12-09, `a794436`)
- Replace item-store scaffold with backend-dispatch CLI (2026-12-08, `2844f92`)
- Update alsa-subsystem lib docs to reflect real implementation (2026-12-07, `a6ded1d`)
- Remove ALSA CRUD stub; expose real alsa module as CLI (2026-12-07, `6bffaba`)
- alsa-subsystem: clippy cleanup (2026-12-07, `b4a966f`)
- alsa-subsystem: clippy cleanup (2026-12-07, `06f688f`)
- alsa-subsystem: real procfs/amixer access (2026-12-07, `8008fd1`)
