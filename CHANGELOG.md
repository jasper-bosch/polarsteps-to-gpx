# Changelog


## Unreleased

### Added

- Print a confirmation message with the number of points written when the program finishes successfully.

### Fixed

- Propagate file-read errors so the program exits with a non-zero exit code on failure.
- Exit with an error when the JSON file has no `locations` array, instead of writing an empty .gpx file.
- `--help` now describes the `--input` and `--output` arguments.
- Keep fractional seconds in timestamps, so points recorded within the same second are sorted correctly. See [#7](https://github.com/jasper-bosch/polarsteps-to-gpx/pull/7).

### Changed

- Output path is now derived by changing only the extension of the input path.
- Error messages name the file that couldn't be written and show the full chain of causes.
- Write the .gpx file through a buffer, which makes writing long tracks faster.


## 0.1.3 - 2026-05-17

### Fixed

- Support floating-point Unix timestamps in locations.json. See [#5](https://github.com/jasper-bosch/polarsteps-to-gpx/issues/5).

### Changed

- Switched to [anyhow](https://crates.io/crates/anyhow) to handle errors.


## 0.1.2 - 2025-06-01

### Changed

- Make `input` and `output` arguments optional. Look for `locations.json` in current directory when `input` is empty. See [#2](https://github.com/jasper-bosch/polarsteps-to-gpx/issues/2).
