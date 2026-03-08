#!/usr/bin/env python3
"""Macro tests — requires OT hardware connected via MC8.

Run ot_midi_engine.py first, then run this script.
Watch the Octatrack to confirm the crossfader, mute, and filter move.
"""

import json
import socket
import sys
import time


def send_cmd(sock, cmd):
    sock.sendall((json.dumps(cmd) + "\n").encode())
    data = b""
    while b"\n" not in data:
        chunk = sock.recv(4096)
        if not chunk:
            break
        data += chunk
    return json.loads(data.strip())


def main():
    host, port = "127.0.0.1", 9100
    print(f"Connecting to {host}:{port} ...")
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    try:
        sock.connect((host, port))
    except ConnectionRefusedError:
        print("ERROR: Cannot connect. Is ot_midi_engine.py running?")
        sys.exit(1)

    print("\n--- Macro: scene_morph (crossfader 0→127 over 2s) ---")
    print("Watch the OT crossfader...")
    resp = send_cmd(sock, {
        "cmd": "macro", "name": "scene_morph",
        "ch": 11, "from": 0, "to": 127, "ms": 2000,
    })
    print(f"  Response: {resp}")
    time.sleep(1)

    print("\n--- Macro: scene_morph (crossfader 127→0 over 2s) ---")
    resp = send_cmd(sock, {
        "cmd": "macro", "name": "scene_morph",
        "ch": 11, "from": 127, "to": 0, "ms": 2000,
    })
    print(f"  Response: {resp}")
    time.sleep(1)

    print("\n--- Macro: mute_toggle ON ---")
    resp = send_cmd(sock, {
        "cmd": "macro", "name": "mute_toggle",
        "ch": 11, "on": True,
    })
    print(f"  Response: {resp}")
    time.sleep(2)

    print("\n--- Macro: mute_toggle OFF ---")
    resp = send_cmd(sock, {
        "cmd": "macro", "name": "mute_toggle",
        "ch": 11, "on": False,
    })
    print(f"  Response: {resp}")

    print("\n--- Filter sweep (FX1 param1 0→127) ---")
    for v in range(0, 128, 4):
        send_cmd(sock, {"cmd": "cc", "ch": 11, "cc": 34, "val": v})
        time.sleep(0.03)
    print("  Done")

    sock.close()
    print("\nAll macro tests sent. Confirm visually on Octatrack.")


if __name__ == "__main__":
    main()
