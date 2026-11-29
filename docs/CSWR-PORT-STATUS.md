# CSWR RT950 Pro Enhanced — fork development notes

This repository is a public development fork of Ferrite. The CSWR work is maintained on
`cswr/base-v0.9.8`, based on upstream Ferrite 0.9.8 commit
`54a1c627d1365f6b0ef0462e8081e4a4d0413a01`.

## Project identity and licensing

- This is an unofficial derivative project; it is not endorsed by FerriteFW or Radtel.
- Preserve the upstream PolyForm Noncommercial 1.0.0 license and all upstream copyright and third-party notices.
- Do not use Ferrite names or logos as the product identity for a changed build. Use CSWR RT950 Pro Enhanced branding.
- Do not distribute or use commercially without confirming the applicable license permissions.

## CSWR changes currently committed

- Added the `CSWR Green` theme as theme index 4.
- Added black grounds and green text/indicators to the UI theme mapper.
- Added green-mode handling for selected-row ink and outlined dim fills.
- Added theme mapping and contrast tests.
- Added `CSWR Green` to the theme choice list in radio settings.
- Expanded the SAME parser to retain all 31 location codes allowed by a header, rather than only the first four; added a regression test for all 31.
- Added a fixed-size Morse timing decoder in `ferrite-core` with synthetic SOS and digit tests. It accepts tone-on/tone-off run durations and performs no heap allocation or floating-point math.
- Added a GitHub Actions workflow at `.github/workflows/cswr-check.yml` to run Rust tests and Clippy checks on CSWR branch pushes and pull requests.

## Display target

| Mode | Background | Main text and indicators |
|---|---|---|
| CSWR Green (day) | Black | Bright green |
| Night Red | Black | Red |

The CSWR Green option is a selectable theme in the source. The Morse decoder currently accepts tone-envelope run timings; the audio tone detector and on-screen output are not yet integrated. Neither feature has been compiled, installed, or validated on physical radio hardware.

## Verification status

The branch has source-level tests and a CI workflow definition. A passing workflow run has not yet been confirmed. Do not describe this source as a verified firmware image or flash it to a radio.

Before any radio installation, validate the exact hardware revision, flash layout, backup/restore path, firmware packaging and signing, and recovery procedure. Keep factory calibration and bootloader regions protected.
