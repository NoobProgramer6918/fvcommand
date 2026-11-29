# fvcommand

> [!WARNING]
> This project is not ready for usage — it is still being written.

A voice-activated command tool. Say the wake word, then a
command, and fvcommand runs the matching action.

Example: "freevie, open firefox" wakes the program, transcribes the command, and
runs the configured action for "open firefox".

## How it works

1. Listens for the wake word.
2. Captures microphone audio after the wake word.
3. Transcribes the speech to text.
4. Matches the text against configured commands.
5. Runs the action defined for the matched command.

## Config

Commands and their actions are defined in a TOML config file. The default wake
word is `freevie` (see `res/config.toml`).

## Status

Work in progress — core voice pipeline (wake word, capture, transcription) and other things are
still being implemented.

## License

Mozilla Public License 2.0 — see [LICENSE](LICENSE).