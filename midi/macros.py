""" Loom — Macro Engine

High-level actions that translate to sequences of MIDI CC messages. Each macro is a generator that yields CCMessage objects, allowing the MidiSender to pace them with rate limiting.

Usage: from macros import MacroEngine engine = MacroEngine(midi\_sender) engine.execute("scene\_morph", position=64) """

import time import threading import logging from dataclasses import dataclass, field

from ot\_midi\_engine import CCMessage, MidiSender import ot\_cc\_map as cc

log = logging.getLogger("loom.macros")

# \---------------------------------------------------------------------------

# Macro definitions

# \---------------------------------------------------------------------------

class MacroEngine: """ Translates high-level musical actions into CC sequences. All macros are non-blocking — they queue messages to MidiSender. """

```
def __init__(self, midi: MidiSender, default_channel: int = 11):
    self._midi = midi
    self._ch = default_channel
    self._mute_groups: dict[str, list[int]] = {}
    self._mute_states: dict[int, bool] = {}  # track_num → muted?
    self._morph_thread: threading.Thread | None = None
    self._morph_running = False

# -- Scene Morph ----------------------------------------------------------

def scene_morph(self, position: int):
    """
    Set crossfader position. 0=Scene A, 127=Scene B.
    Called continuously from a slider.
    """
    val = max(0, min(127, position))
    self._midi.send(CCMessage(self._ch, cc.SCENE["crossfader"], val))
    log.info("MACRO scene_morph pos=%d", val)

def scene_morph_auto(self, start: int, end: int, duration_sec: float, steps: int = 64):
    """
    Automated morph from start to end over duration.
    Runs in background thread. Call scene_morph_stop() to cancel.
    """
    self._morph_running = True

    def _run():
        step_time = duration_sec / steps
        for i in range(steps + 1):
            if not self._morph_running:
                break
            pos = int(start + (end - start) * i / steps)
            self._midi.send(CCMessage(self._ch, cc.SCENE["crossfader"], max(0, min(127, pos))))
            time.sleep(step_time)
        self._morph_running = False
        log.info("MACRO scene_morph_auto complete")

    self._morph_thread = threading.Thread(target=_run, daemon=True)
    self._morph_thread.start()
    log.info("MACRO scene_morph_auto %d→%d over %.1fs", start, end, duration_sec)

def scene_morph_stop(self):
    self._morph_running = False
    log.info("MACRO scene_morph_auto stopped")

# -- Track Mute Group -----------------------------------------------------

def define_mute_group(self, name: str, tracks: list[int]):
    """
    Define a mute group. tracks = list of track channels (1-8).
    Example: define_mute_group("drums", [1, 2])
    """
    self._mute_groups[name] = tracks
    log.info("MACRO mute_group defined: %s = %s", name, tracks)

def toggle_mute_group(self, name: str):
    """
    Toggle all tracks in a mute group simultaneously.
    """
    tracks = self._mute_groups.get(name, [])
    if not tracks:
        log.warning("MACRO mute_group '%s' not found", name)
        return

    # Determine target state: if any track in group is unmuted, mute all
    any_unmuted = any(not self._mute_states.get(t, False) for t in tracks)
    target_val = 127 if any_unmuted else 0

    messages = []
    for track_ch in tracks:
        messages.append(CCMessage(track_ch, cc.TRACK["mute"], target_val))
        self._mute_states[track_ch] = (target_val > 0)

    self._midi.send_batch(messages, interval_ms=5)
    state = "MUTED" if target_val > 0 else "UNMUTED"
    log.info("MACRO mute_group '%s' → %s (%s)", name, state, tracks)

# -- Filter Sweep ---------------------------------------------------------

def filter_sweep(self, tracks: list[int], value: int):
    """
    Apply same filter value to FX1 param1 across multiple tracks.
    Designed to be called continuously from a single slider.
    """
    val = max(0, min(127, value))
    messages = [CCMessage(ch, cc.FX1["param1"], val) for ch in tracks]
    self._midi.send_batch(messages, interval_ms=5)

def filter_sweep_auto(self, tracks: list[int], start: int, end: int,
                      duration_sec: float, steps: int = 64):
    """Automated filter sweep across tracks."""
    self._morph_running = True

    def _run():
        step_time = duration_sec / steps
        for i in range(steps + 1):
            if not self._morph_running:
                break
            val = int(start + (end - start) * i / steps)
            val = max(0, min(127, val))
            messages = [CCMessage(ch, cc.FX1["param1"], val) for ch in tracks]
            self._midi.send_batch(messages, interval_ms=5)
            time.sleep(step_time)
        self._morph_running = False
        log.info("MACRO filter_sweep_auto complete")

    self._morph_thread = threading.Thread(target=_run, daemon=True)
    self._morph_thread.start()
    log.info("MACRO filter_sweep_auto %d→%d over %.1fs on %s", start, end, duration_sec, tracks)

# -- Pattern Transition ---------------------------------------------------

def pattern_transition(self, pattern: int, style: str = "cut"):
    """
    Trigger pattern change with transition style.
    pattern: 0-127 (Program Change value)
    style: "cut" | "fade_out" | "filter_down"

    Note: actual Program Change is sent as a separate MIDI message type.
    Fade/filter are pre-transition CC sequences before the PC.
    """
    if style == "fade_out":
        # Ramp track level down before switching
        for v in range(127, -1, -4):
            self._midi.send(CCMessage(self._ch, cc.TRACK["level"], max(0, v)))
        self._send_program_change(pattern)
        # Ramp back up
        for v in range(0, 128, 4):
            self._midi.send(CCMessage(self._ch, cc.TRACK["level"], min(127, v)))

    elif style == "filter_down":
        # Sweep filter down before switching
        for v in range(127, -1, -4):
            self._midi.send(CCMessage(self._ch, cc.FX1["param1"], max(0, v)))
        self._send_program_change(pattern)
        self._midi.send(CCMessage(self._ch, cc.FX1["param1"], 127))

    else:  # "cut"
        self._send_program_change(pattern)

    log.info("MACRO pattern_transition pat=%d style=%s", pattern, style)

def _send_program_change(self, program: int):
    """Send MIDI Program Change (not CC)."""
    # Program Change: 0xC0 | (channel - 1), program
    status = 0xC0 | (self._ch - 1)
    if self._midi._out:
        self._midi._out.send_message([status, program])
        log.info("SENT PC ch=%d program=%d", self._ch, program)

# -- Quick Save Snapshot --------------------------------------------------

def snapshot(self, name: str) -> dict:
    """
    Capture current macro state as a named snapshot.
    Returns dict that can be serialized to JSON.
    (Actual OT parameter read-back is not possible via MIDI,
     so this captures Loom's last-sent values.)
    """
    snap = {
        "name": name,
        "timestamp": time.time(),
        "mute_groups": dict(self._mute_groups),
        "mute_states": dict(self._mute_states),
    }
    log.info("MACRO snapshot saved: %s", name)
    return snap

# -- Dispatch from TCP commands -------------------------------------------

def dispatch(self, cmd: dict) -> dict:
    """
    Handle macro commands from TCP.
    Format: {"type": "macro", "macro": "<name>", ...params}
    """
    name = cmd.get("macro", "")

    if name == "scene_morph":
        self.scene_morph(cmd.get("position", 64))
        return {"ok": True, "macro": name}

    elif name == "scene_morph_auto":
        self.scene_morph_auto(
            cmd.get("start", 0),
            cmd.get("end", 127),
            cmd.get("duration", 4.0),
            cmd.get("steps", 64),
        )
        return {"ok": True, "macro": name}

    elif name == "scene_morph_stop":
        self.scene_morph_stop()
        return {"ok": True, "macro": name}

    elif name == "define_mute_group":
        self.define_mute_group(cmd["name"], cmd["tracks"])
        return {"ok": True, "macro": name}

    elif name == "toggle_mute_group":
        self.toggle_mute_group(cmd["group"])
        return {"ok": True, "macro": name}

    elif name == "filter_sweep":
        self.filter_sweep(cmd.get("tracks", [1,2,3,4,5,6,7,8]), cmd.get("value", 64))
        return {"ok": True, "macro": name}

    elif name == "filter_sweep_auto":
        self.filter_sweep_auto(
            cmd.get("tracks", [1,2,3,4,5,6,7,8]),
            cmd.get("start", 0),
            cmd.get("end", 127),
            cmd.get("duration", 4.0),
        )
        return {"ok": True, "macro": name}

    elif name == "pattern_transition":
        self.pattern_transition(cmd.get("pattern", 0), cmd.get("style", "cut"))
        return {"ok": True, "macro": name}

    elif name == "snapshot":
        snap = self.snapshot(cmd.get("name", "unnamed"))
        return {"ok": True, "macro": name, "snapshot": snap}

    else:
        return {"ok": False, "error": f"Unknown macro: {name}"}
```