#!/usr/bin/env python3
"""Basic tests for ot_midi_engine — connects to the TCP server and sends commands."""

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

    passed = 0
    failed = 0

    # Test 1: list_params
    resp = send_cmd(sock, {"cmd": "list_params"})
    if "params" in resp and "track_level" in resp["params"]:
        print("[PASS] list_params")
        passed += 1
    else:
        print(f"[FAIL] list_params: {resp}")
        failed += 1

    # Test 2: send CC by number
    resp = send_cmd(sock, {"cmd": "cc", "ch": 11, "cc": 46, "val": 80})
    if resp.get("ok") and resp.get("cc") == 46:
        print("[PASS] cc by number (CC46=80)")
        passed += 1
    else:
        print(f"[FAIL] cc by number: {resp}")
        failed += 1

    # Test 3: send CC by param name
    resp = send_cmd(sock, {"cmd": "cc", "ch": 11, "param": "track_level", "val": 64})
    if resp.get("ok") and resp.get("cc") == 46:
        print("[PASS] cc by param name (track_level=64)")
        passed += 1
    else:
        print(f"[FAIL] cc by param name: {resp}")
        failed += 1

    # Test 4: send CC with value clamping
    resp = send_cmd(sock, {"cmd": "cc", "ch": 11, "cc": 48, "val": 0})
    if resp.get("ok"):
        print("[PASS] crossfader = 0")
        passed += 1
    else:
        print(f"[FAIL] crossfader: {resp}")
        failed += 1

    # Test 5: unknown command
    resp = send_cmd(sock, {"cmd": "bogus"})
    if "error" in resp:
        print("[PASS] unknown command returns error")
        passed += 1
    else:
        print(f"[FAIL] unknown command: {resp}")
        failed += 1

    sock.close()

    print(f"\n{passed} passed, {failed} failed")
    if failed == 0:
        print("All tests passed")
    sys.exit(failed)


if __name__ == "__main__":
    main()
