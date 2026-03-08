# Loom Control

Octatrack MKII control surface — VST3/CLAP plugin + MIDI engine.

## Components

| Directory | Description |
|-----------|-------------|
| `plugin/` | VST3/CLAP plugin (Rust, nih-plug + egui) |
| `midi/` | TCP→MIDI bridge engine (Python, rtmidi) |
| `maxforlive/` | Max for Live device |

## Quick Start

### VST3 Plugin

```bash
cd plugin
cargo xtask bundle loom-control --release
```

The built plugin will be in `plugin/target/bundled/`.

### MIDI Engine

```bash
pip install -r midi/requirements.txt
python midi/ot_midi_engine.py --serve
```

The engine listens on `127.0.0.1:9100` by default and routes to Morningstar MC8.

## Architecture

```
VST3 Plugin (egui GUI)
    ↓ TCP (JSON, port 9100)
MIDI Engine (Python)
    ↓ MIDI
Morningstar MC8
    ↓ MIDI
Octatrack MKII
```

## License

See [LICENSE](LICENSE).
