# AGENTS.md

Agent guidance for this repo. [CONTRIBUTING.md](CONTRIBUTING.md) is the source of truth for setup, build/run, CI checks, platform support, project layout, and the branch/PR workflow — read it first. This file only covers what an agent needs on top of that.

## Rules

- Run the checks in [CI & checks](CONTRIBUTING.md#ci--checks) before finishing work.
- Log with the `log` macros, not `println!`.
- End the program through `exit_program` with `EXIT_SUCCESS`/`EXIT_FAILURE`.
- No custom error framework — use plain `Result`/`?`.
- Async work runs on `tokio`.
- Keep UI code under `src/ui/`; keep logic outside it so it's testable without a window or mic.

## Gotchas

- Only the files in [Project layout](CONTRIBUTING.md#project-layout) exist; don't assume modules that aren't there yet.
- Import the GUI through `eframe::egui`; the separate `egui` dependency is redundant.
- The app needs a display: `build`, `clippy`, and `test` run headless, but launching the app does not — don't try to run it in a sandbox or CI.
- `cpal` capture can fail in sandboxes, CI, or VMs with no audio device.
- There are no tests yet; add one when you add non-trivial logic.
- Config is read from TOML (`toml` crate); keep parsing separate from side effects.
