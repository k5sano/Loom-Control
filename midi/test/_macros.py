""" Integration test for macro engine. Start engine first: python ot\_midi\_engine.py

Then run: python test\_macros.py

Connect OT and watch it respond! """

import socket import json import time

HOST = "127.0.0.1" PORT = 9100

def send(sock: socket.socket, cmd: dict) -> dict: payload = json.dumps(cmd) + "\\n" sock.sendall(payload.encode()) buf = "" while "\\n" not in buf: buf += sock.recv(4096).decode() return json.loads(buf.strip())

def main(): sock = socket.socket(socket.AF\_INET, socket.SOCK\_STREAM) sock.connect((HOST, PORT)) print("Connected to Loom MIDI Engine\\n")

```
# --- 1. Scene Morph: sweep crossfader A→B ---
print("=== Scene Morph (manual sweep) ===")
for pos in range(0, 128, 16):
    r = send(sock, {"type": "macro", "macro": "scene_morph", "position": pos})
    print(f"  crossfader={pos:3d}  {r}")
    time.sleep(0.05)

time.sleep(0.5)

# --- 2. Scene Morph Auto: A→B over 2 seconds ---
print("\n=== Scene Morph Auto (A→B, 2s) ===")
r = send(sock, {
    "type": "macro", "macro": "scene_morph_auto",
    "start": 0, "end": 127, "duration": 2.0, "steps": 32
})
print(f"  {r}")
time.sleep(2.5)

# --- 3. Mute Groups ---
print("\n=== Mute Groups ===")

# Define groups
r = send(sock, {
    "type": "macro", "macro": "define_mute_group",
    "name": "drums", "tracks": [1, 2]
})
print(f"  define drums: {r}")

r = send(sock, {
    "type": "macro", "macro": "define_mute_group",
    "name": "synths", "tracks": [3, 4, 5]
})
print(f"  define synths: {r}")

# Toggle drums mute
r = send(sock, {"type": "macro", "macro": "toggle_mute_group", "group": "drums"})
print(f"  toggle drums (mute): {r}")
time.sleep(1.0)

r = send(sock, {"type": "macro", "macro": "toggle_mute_group", "group": "drums"})
print(f"  toggle drums (unmute): {r}")
time.sleep(0.5)

# --- 4. Filter Sweep ---
print("\n=== Filter Sweep (all tracks, 0→127) ===")
r = send(sock, {
    "type": "macro", "macro": "filter_sweep_auto",
    "tracks": [1, 2, 3, 4, 5, 6, 7, 8],
    "start": 0, "end": 127, "duration": 3.0
})
print(f"  {r}")
time.sleep(3.5)

# --- 5. Pattern Transition ---
print("\n=== Pattern Transition (fade_out → pattern 2) ===")
r = send(sock, {
    "type": "macro", "macro": "pattern_transition",
    "pattern": 1, "style": "fade_out"
})
print(f"  {r}")
time.sleep(1.0)

# --- 6. Snapshot ---
print("\n=== Snapshot ===")
r = send(sock, {"type": "macro", "macro": "snapshot", "name": "test_session_01"})
print(f"  {r}")

sock.close()
print("\n=== All macro tests complete ===")
```

if **name** == "**main**": main()