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

- Commit `e5296cca30466d596eecc7d3da1414b506e18119`: the CSWR validation workflow passed on 2026-11-29. Host unit/integration tests, Clippy with warnings denied, and the receive-only radio firmware Clippy check all passed.
- Commit `18b21c7300800e63d888b1a392dc6a03c797571e`: expanded the CSWR workflow to lint receive-only, transmit, bench-transmit and bench firmware configurations; lint the backup reader; and compile bring-up, transmit, bench-transmit, receive-only and backup-reader images. This expanded matrix must pass before proceeding to a radio test.
- The expanded CI checks are compile-time validation only. They do not prove RF performance, SAME reception, FIPS location filtering, Morse audio detection/display, GPS/APRS behavior, or safe operation on a physical radio.

### Hardware validation gate

Do not flash this branch to a daily-use radio yet. Before a controlled bench installation:

1. Identify and record the exact RT-950 Pro hardware/board revision and stock firmware model tag.
2. Make and independently verify a full-chip backup, including calibration and the stock marker; keep a second copy offline.
3. Confirm the backup has no pending stock Bluetooth/phone update and that the flash layout matches the target.
4. Build and inspect the exact unsigned CSWR update package; verify its manifest, hashes, target regions, image size and protected flash ranges.
5. Use a dedicated test radio and current-limited bench supply. Keep transmit disabled initially; confirm boot, display, controls, receive audio, GPS and storage before any transmit test.
6. Confirm the documented stock-restore and bootloader recovery path before starting. Never write calibration, bootloader or update regions.

SAME/FIPS and Morse features require separate end-to-end tests with known-good RF/audio inputs. A parser unit test alone is not proof that the radio decodes and presents a real alert.
