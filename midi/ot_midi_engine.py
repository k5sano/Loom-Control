#!/usr/bin/env python3
"""Loom MIDI CC Engine for Octatrack.

TCP server (default 127.0.0.1:9100) that accepts JSON commands and sends
MIDI CC messages to the Octatrack via python-rtmidi.

Also usable as a CLI tool for quick testing.

Protocol (one JSON object per line):
  Legacy format:
    {"cmd": "cc", "ch": 11, "cc": 46, "val": 80}
    {"cmd": "cc", "ch": 11, "param": "track_level", "val": 80}
    {"cmd": "list_params"}
    {"cmd": "macro", "name": "scene_morph", "from": 0, "to": 127, "ms": 2000}

  Bridge format (loom-bridge.js / VST3):
    {"type": "cc", "channel": 11, "cc": 46, "value": 80}
    {"type": "macro", "macro": "scene_morph", "position": 64}
    {"type": "macro", "macro": "filter_sweep", "tracks": [1,2,3], "value": 80}
    {"type": "macro", "macro": "toggle_mute_group", "group": "drums"}
    {"type": "macro", "macro": "define_mute_group", "name": "drums", "tracks": [1,2]}
    {"type": "macro", "macro": "pattern_transition", "pattern": 5, "style": "cut"}
    {"type": "macro", "macro": "snapshot", "name": "my_snapshot"}
    {"type": "ping"}
"""

import argparse
import json
import socket
import sys
import threading
import time

import rtmidi

# ---------------------------------------------------------------------------
# Octatrack MIDI CC Map (official, per-track offsets applied by channel)
# ---------------------------------------------------------------------------
OT_CC_MAP = {
    # SRC / Playback (CC 16-21)
    "src_param1": 16,
    "src_param2": 17,
    "src_param3": 18,
    "src_param4": 19,
    "src_param5": 20,
    "src_param6": 21,
    # AMP (CC 22-27)
    "amp_attack": 22,
    "amp_hold": 23,
    "amp_release": 24,
    "amp_volume": 25,
    "amp_balance": 26,
    "amp_param6": 27,
    # LFO (CC 28-33)
    "lfo_speed1": 28,
    "lfo_speed2": 29,
    "lfo_speed3": 30,
    "lfo_depth1": 31,
    "lfo_depth2": 32,
    "lfo_depth3": 33,
    # FX1 (CC 34-39)
    "fx1_param1": 34,
    "fx1_param2": 35,
    "fx1_param3": 36,
    "fx1_param4": 37,
    "fx1_param5": 38,
    "fx1_param6": 39,
    # FX2 (CC 40-45)
    "fx2_param1": 40,
    "fx2_param2": 41,
    "fx2_param3": 42,
    "fx2_param4": 43,
    "fx2_param5": 44,
    "fx2_param6": 45,
    # Track Control
    "track_level": 46,
    "cue_level": 47,
    "crossfader": 48,
    "track_mute": 49,
    "track_solo": 50,
    "track_cue": 51,
    "track_arm": 52,
    "recorder_arm": 53,
    "all_arm": 54,
    "scene_a": 55,
    "scene_b": 56,
    # Pickup
    "pickup_src_ab_level": 57,
    "pickup_src_cd_level": 58,
    # MIDI Track Mutes (112-119)
    "midi_track1_mute": 112,
    "midi_track2_mute": 113,
    "midi_track3_mute": 114,
    "midi_track4_mute": 115,
    "midi_track5_mute": 116,
    "midi_track6_mute": 117,
    "midi_track7_mute": 118,
    "midi_track8_mute": 119,
}


class MidiEngine:
    def __init__(self, port_index=None, device_name=None):
        self.midi_out = rtmidi.MidiOut()
        self.port_index = None
        self.port_name = None
        if port_index is not None:
            self._open_by_index(port_index)
        elif device_name is not None:
            self._open_by_name(device_name)

    @staticmethod
    def list_ports():
        m = rtmidi.MidiOut()
        ports = []
        for i in range(m.get_port_count()):
            ports.append((i, m.get_port_name(i)))
        del m
        return ports

    def _open_by_index(self, index):
        self.midi_out.open_port(index)
        self.port_index = index
        self.port_name = self.midi_out.get_port_name(index)

    def _open_by_name(self, name):
        for i in range(self.midi_out.get_port_count()):
            if name.lower() in self.midi_out.get_port_name(i).lower():
                self._open_by_index(i)
                return
        raise RuntimeError(f"No MIDI port matching '{name}' found")

    def send_cc(self, channel, cc, value):
        channel = max(1, min(16, channel))
        cc = max(0, min(127, cc))
        value = max(0, min(127, value))
        status = 0xB0 | (channel - 1)
        self.midi_out.send_message([status, cc, value])

    def send_param(self, channel, param_name, value):
        cc = OT_CC_MAP.get(param_name)
        if cc is None:
            raise ValueError(f"Unknown param '{param_name}'. Use --params to list.")
        self.send_cc(channel, cc, value)

    def close(self):
        self.midi_out.close_port()


# ---------------------------------------------------------------------------
# Mute Groups
# ---------------------------------------------------------------------------

mute_groups = {}       # name -> list of track numbers
mute_group_state = {}  # name -> bool (True = muted)

# ---------------------------------------------------------------------------
# Macros
# ---------------------------------------------------------------------------

def macro_scene_morph(engine, channel, start, end, duration_ms, steps=64):
    dt = duration_ms / 1000.0 / steps
    for i in range(steps + 1):
        val = int(start + (end - start) * i / steps)
        engine.send_cc(channel, OT_CC_MAP["crossfader"], val)
        time.sleep(dt)


def macro_mute_toggle(engine, channel, track, on=True):
    engine.send_cc(channel, OT_CC_MAP["track_mute"], 127 if on else 0)


# ---------------------------------------------------------------------------
# TCP Server
# ---------------------------------------------------------------------------

def handle_client(conn, engine, default_ch):
    buf = b""
    with conn:
        while True:
            data = conn.recv(4096)
            if not data:
                break
            buf += data
            while b"\n" in buf:
                line, buf = buf.split(b"\n", 1)
                line = line.strip()
                if not line:
                    continue
                try:
                    msg = json.loads(line)
                    resp = process_command(engine, msg, default_ch)
                    conn.sendall((json.dumps(resp) + "\n").encode())
                except Exception as e:
                    conn.sendall((json.dumps({"error": str(e)}) + "\n").encode())


def normalize_msg(msg):
    """Normalize bridge format (type/channel/value/macro) to legacy format (cmd/ch/val/name).

    Bridge: {"type":"macro", "macro":"define_mute_group", "name":"drums", "tracks":[1,2]}
    Legacy: {"cmd":"macro", "name":"define_mute_group", "group_name":"drums", "tracks":[1,2]}
    """
    if "type" in msg:
        out = dict(msg)
        out["cmd"] = out.pop("type")
        if "channel" in out:
            out["ch"] = out.pop("channel")
        if "value" in out:
            out["val"] = out.pop("value")
        if "macro" in out:
            macro_name = out.pop("macro")
            if macro_name == "define_mute_group" and "name" in out:
                out["group_name"] = out.pop("name")
            elif macro_name == "snapshot" and "name" in out:
                out["snap_name"] = out.pop("name")
            out["name"] = macro_name
        return out
    return msg


def process_command(engine, msg, default_ch):
    msg = normalize_msg(msg)
    cmd = msg.get("cmd", "cc")
    ch = msg.get("ch", default_ch)

    if cmd == "ping":
        return {"ok": True, "pong": True}

    if cmd == "note_on":
        note = int(msg.get("note", 60))
        velocity = int(msg.get("velocity", msg.get("vel", 100)))
        note = max(0, min(127, note))
        velocity = max(0, min(127, velocity))
        status = 0x90 | (ch - 1)
        engine.midi_out.send_message([status, note, velocity])
        return {"ok": True, "note_on": note, "velocity": velocity, "ch": ch}

    if cmd == "note_off":
        note = int(msg.get("note", 60))
        note = max(0, min(127, note))
        status = 0x80 | (ch - 1)
        engine.midi_out.send_message([status, note, 0])
        return {"ok": True, "note_off": note, "ch": ch}

    if cmd == "cc":
        if "param" in msg:
            engine.send_param(ch, msg["param"], msg["val"])
            cc_num = OT_CC_MAP[msg["param"]]
        else:
            cc_num = msg["cc"]
            engine.send_cc(ch, cc_num, msg["val"])
        return {"ok": True, "ch": ch, "cc": cc_num, "val": msg["val"]}

    elif cmd == "list_params":
        return {"params": OT_CC_MAP}

    elif cmd == "macro":
        name = msg["name"]

        if name == "scene_morph":
            if "position" in msg:
                # Bridge format: instant crossfader set
                engine.send_cc(ch, OT_CC_MAP["crossfader"], int(msg["position"]))
            else:
                # Legacy format: timed morph
                macro_scene_morph(
                    engine, ch,
                    msg.get("from", 0), msg.get("to", 127),
                    msg.get("ms", 2000),
                )
            return {"ok": True, "macro": name}

        elif name == "filter_sweep":
            val = int(msg.get("val", msg.get("value", 0)))
            tracks = msg.get("tracks", [1, 2, 3, 4, 5, 6, 7, 8])
            for track in tracks:
                engine.send_cc(track, OT_CC_MAP["fx1_param1"], val)
            return {"ok": True, "macro": name}

        elif name == "mute_toggle":
            macro_mute_toggle(engine, ch, msg.get("track", 1), msg.get("on", True))
            return {"ok": True, "macro": name}

        elif name == "define_mute_group":
            gname = msg.get("group_name", "unknown")
            tracks = msg.get("tracks", [])
            mute_groups[gname] = tracks
            mute_group_state[gname] = False
            return {"ok": True, "macro": name, "group": gname}

        elif name == "toggle_mute_group":
            group = msg.get("group", "")
            if group not in mute_groups:
                return {"error": f"Unknown mute group: {group}"}
            currently_muted = mute_group_state.get(group, False)
            new_state = not currently_muted
            mute_group_state[group] = new_state
            val = 127 if new_state else 0
            for track in mute_groups[group]:
                engine.send_cc(track, OT_CC_MAP["track_mute"], val)
            return {"ok": True, "macro": name, "group": group, "muted": new_state}

        elif name == "pattern_transition":
            pattern = int(msg.get("pattern", 0))
            style = msg.get("style", "cut")
            # Send program change for pattern selection on auto channel
            # PC message: 0xC0 | (ch-1), program
            status = 0xC0 | (ch - 1)
            engine.midi_out.send_message([status, pattern])
            if style == "fade_out":
                # Fade crossfader to 0 over 1s
                threading.Thread(
                    target=macro_scene_morph,
                    args=(engine, ch, 127, 0, 1000),
                    daemon=True,
                ).start()
            elif style == "filter_down":
                # Sweep filter down over 1s
                for i in range(64, -1, -1):
                    val = i * 2
                    for t in range(1, 9):
                        engine.send_cc(t, OT_CC_MAP["fx1_param1"], val)
                    time.sleep(1.0 / 64)
            return {"ok": True, "macro": name, "pattern": pattern, "style": style}

        elif name == "snapshot":
            snap_name = msg.get("snap_name", msg.get("name", "unnamed"))
            # Log snapshot (no OT equivalent, but useful for state tracking)
            print(f"[snapshot] {snap_name}")
            return {"ok": True, "macro": name, "snapshot": snap_name}

        else:
            return {"error": f"Unknown macro: {name}"}

    return {"error": f"Unknown cmd: {cmd}"}


def run_server(engine, host, port, default_ch):
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind((host, port))
    srv.listen(4)
    print(f"TCP listening on {host}:{port}")
    try:
        while True:
            conn, addr = srv.accept()
            t = threading.Thread(target=handle_client, args=(conn, engine, default_ch), daemon=True)
            t.start()
    except KeyboardInterrupt:
        pass
    finally:
        srv.close()


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------

def main():
    parser = argparse.ArgumentParser(description="Loom MIDI CC Engine for Octatrack")
    parser.add_argument("--list", action="store_true", help="List MIDI output ports")
    parser.add_argument("--params", action="store_true", help="List OT parameter names")
    parser.add_argument("--device", type=str, default="MC8", help="MIDI device name (partial match, default: MC8)")
    parser.add_argument("--port", type=int, default=None, help="MIDI port index")
    parser.add_argument("--ch", type=int, default=11, help="MIDI channel (default: 11)")
    parser.add_argument("--cc", type=int, default=None, help="CC number")
    parser.add_argument("--param", type=str, default=None, help="Parameter name")
    parser.add_argument("--val", type=int, default=None, help="Value (0-127)")
    parser.add_argument("--serve", action="store_true", help="Run as TCP server (default mode)")
    parser.add_argument("--host", type=str, default="127.0.0.1", help="Server host")
    parser.add_argument("--tcp-port", type=int, default=9100, help="Server TCP port")
    args = parser.parse_args()

    if args.list:
        ports = MidiEngine.list_ports()
        if not ports:
            print("No MIDI output ports found.")
        for i, name in ports:
            print(f"  [{i}] {name}")
        return

    if args.params:
        for name, cc in sorted(OT_CC_MAP.items(), key=lambda x: x[1]):
            print(f"  CC{cc:3d}  {name}")
        return

    # One-shot CC send
    if args.cc is not None or args.param is not None:
        if args.val is None:
            parser.error("--val is required for CC send")
        engine = MidiEngine(port_index=args.port, device_name=args.device)
        print(f"Opened MIDI port: {engine.port_name}")
        if args.param:
            engine.send_param(args.ch, args.param, args.val)
            print(f"Sent CC{OT_CC_MAP[args.param]} ({args.param}) = {args.val} on ch{args.ch}")
        else:
            engine.send_cc(args.ch, args.cc, args.val)
            print(f"Sent CC{args.cc} = {args.val} on ch{args.ch}")
        engine.close()
        return

    # Default: server mode
    port_idx = args.port
    if port_idx is None and args.device is None:
        # Auto-detect: try port 1 (MC8 default)
        ports = MidiEngine.list_ports()
        if len(ports) > 1:
            port_idx = 1
        elif ports:
            port_idx = 0
        else:
            print("Error: No MIDI output ports found.", file=sys.stderr)
            sys.exit(1)

    engine = MidiEngine(port_index=port_idx, device_name=args.device)
    print(f"Opened MIDI port {engine.port_index}: {engine.port_name}")
    run_server(engine, args.host, args.tcp_port, args.ch)
    engine.close()


if __name__ == "__main__":
    main()
