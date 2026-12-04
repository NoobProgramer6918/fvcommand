# Contributing to fvcommand

Rough guide. Don't stress too much, but do follow the branch stuff below — that's the important part.

## Getting started

- Clone the repo
- Install a recent **stable Rust** toolchain (`rustup update stable` — the project uses edition 2024, so an older rustc won't cut it)
- `cargo build` — the first build pulls in the GUI, audio, and inference stacks, so it's noticeably slower than a plain toy project. The dependency list and versions live in `Cargo.toml`
- `cargo run` — opens a small, borderless, draggable native window with a placeholder "Test" panel. The voice pipeline (microphone, wake word, transcription) isn't implemented yet, and the app needs a real desktop session (not headless/CI). On first run this also creates the config file at the OS config directory: `%APPDATA%\n6918\fvcommand\config.toml` on Windows, `~/.config/n6918/fvcommand/config.toml` on Linux. It's seeded from `res/config.toml`; `res/config.example.toml` is a fuller reference. Nothing reads the config values yet, though `config::get_config()` returns a `ProgramConfig` for that.
- Logging goes to the console at `info` by default; set `RUST_LOG=debug` on Linux/bash (or `$env:RUST_LOG="debug"` in PowerShell) for more detail

## Reading project docs

- Create the docs and open them with:
  ```shell
  cargo doc --no-deps --document-private-items --open
  ```
- Read the docs.

## Platform support

Windows and Linux are the supported targets (Windows first, Linux close behind). Keep it that way:

- Don't hard-code Windows paths, drive letters, `%APPDATA%`, or shell commands — use `std::path` and keep shell-specific advice out of the code.
- When something really is OS-specific, put it behind `#[cfg(windows)]` / `#[cfg(unix)]` with a working path for both.
- On Linux, `eframe`/`egui` and `cpal` need system dev packages (X11/Wayland, OpenGL, ALSA). A Linux build error about missing headers is usually that, not your code.
- Config/data/cache paths use the `dirs` crate (already a dependency) so the same code lands in `%APPDATA%` on Windows and `~/.config` on Linux — don't invent per-OS path logic.
- CI builds on both Windows and Ubuntu, so a PR that only works on one OS will show up red.

## Project layout

- `src/main.rs` — entry point: logger setup, `EXIT_SUCCESS`/`EXIT_FAILURE` + `exit_program`, config init, UI start
- `src/config.rs` — config path (`config_path!`), config lookup (`config_exists`), first-run creation (`init_config`), the `ProgramConfig` structs, and `get_config()`
- `src/ui.rs` — the `eframe`/`egui` app (`EguiApp`): window setup, custom borderless card, drag and close handling
- `src/ui/ui_windows.rs` — groups the window modules
- `src/ui/ui_windows/test_win.rs` — placeholder "Test" panel used by the app
- `res/config.toml` — default config copied to the user's config directory on first run
- `res/config.example.toml` — fuller commented config reference (commands, audio, transcription, matching, logging)

`.github/` holds CI and Dependabot config. Keep UI code in the `ui` module (`src/ui.rs` plus `src/ui/`) and put logic elsewhere as it grows (audio, wake word, transcription), so it stays testable without a window or a mic.

## Branching

All work happens on **issue-specific branches** named:

```
<did>-<thing>-<type>
```

- `<did>` — the work this branch is for, e.g. `fix`, `implement`, `update`
- `<thing>` — short kebab-case topic, e.g. `mic-latency`, `wake-word-config`
- `<type>` — `issue` for a bug fix, `feature` for new features.

Examples: `fix-mic-latency-issue`, `implement-config-file-feature`.

**`<type>` is optional** for work that is neither a bug fix nor a new feature — docs, chores, CI, refactors. Then the name is just `<did>-<thing>`, e.g. `update-markdowns`.

- **One branch = one issue/feature.**, but if something that creating multiple branches for will slow down
  development then branches like these will be allowed. **Still try to avoid them**.
- Branch from `dev`.
- Merge flow: `<did>-<thing>-<type>` → `dev` → `main`.
  - `dev` is the integration branch, `main` is stable/released.
  - PRs from these branches target `dev`; PRs from `dev` target `main`.
- **Never commit directly to `main`** (and don't commit to `dev` directly either).
- Branches and PRs that predate this rule aren't being renamed — it applies to work started from now on.

## CI & checks

Every push and PR to `dev` or `main` runs `.github/workflows/ci.yml` on **Ubuntu and Windows**. It runs, in this order:

- `cargo clippy --all-targets`
- `cargo build --locked`
- `cargo test --locked`

Run the same locally before pushing. Clippy warnings don't fail CI, but errors do. Keep `Cargo.lock` committed — CI uses `--locked`, so a stale lockfile fails the build; after editing `Cargo.toml`, run `cargo build` and commit the lockfile bump with the change. A red check on one OS only usually means platform-specific code or missing Linux dev packages. Formatting isn't checked in CI, but run `cargo fmt` before pushing to keep diffs clean.

There is one test (`config::tests::bundled_configs_parse`) checking that the bundled configs deserialize. That's thin coverage — add tests when you add logic.

[Dependabot](.github/dependabot.yml) opens weekly PRs for crate and GitHub Actions updates against `dev`. They're grouped for minor/patch bumps; review and merge them rather than ignoring them.

## Commits & PRs

- PRs should link the issue they fix.
- Before merge, `cargo clippy --all-targets`, and `cargo test --locked` must pass by not having errors — see **[CI & checks](#ci--checks)**.

## Reporting issues

Rough checklist:

- What happened vs. what you expected to happen
- How to reproduce it (steps)
- Relevant config / log output
- OS (Windows or Linux) + audio hardware context (this app is heading toward microphone capture, so "which mic / sound card / OS" will matter; for now also note whether the window opened at all and what the console log said)

## Agents

**Using LLM's to help you fix or write code is allowed**, **but** the code must meet quality standards, be working, and follow coding conventions by
the time it's being pushed.
You also need to know what the code is doing. If you ask an agent to write code, and it outputs vulnerable or non-working code,
that's on you.

Agents working in this repo: read [AGENTS.md](AGENTS.md) first.
