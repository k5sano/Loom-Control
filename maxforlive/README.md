# Loom — Max for Live Control Surface

Ableton Live 上から Octatrack のマクロを操作する Max for Live デバイス。

## Architecture

```
Ableton Live
  └─ Loom-Control.amxd (Max for Live)
       └─ loom-bridge.js (Node for Max)
            └─ TCP localhost:9100
                 └─ ot_midi_engine.py (Python)
                      └─ Morningstar MC8 (USB)
                           └─ Octatrack (DIN MIDI)
```

## Setup

1. ot_midi_engine.py をターミナルで起動しておく
   ```
   cd loom/midi && source .venv/bin/activate
   python ot_midi_engine.py
   ```

2. Ableton Live で Loom-Control.amxd を MIDI トラックにドラッグ

3. loom-bridge.js は .amxd と同じフォルダに置く（または Max の search path に追加）

4. デバイス右上の Connect ボタンをクリック → ステータスが "connected" に変わる

## Controls

| UI Element | Function | Engine Command |
|---|---|---|
| Scene Morph slider | Crossfader A↔B | macro: scene_morph |
| Filter Sweep slider | Global filter on all tracks | macro: filter_sweep |
| Track Level slider | Active track volume | cc: 46 |
| Drums / Bass / Synths / FX buttons | Mute group toggle | macro: toggle_mute_group |
| Pattern number + Cut/Fade/Filter | Pattern change with transition | macro: pattern_transition |
| Save Snapshot | Capture current state | macro: snapshot |

## Customizing Mute Groups

loom-bridge.js の muteGroups を編集：

```js
const muteGroups = {
  drums:  [1, 2],      // OT tracks 1-2
  bass:   [3],         // OT track 3
  synths: [4, 5, 6],   // OT tracks 4-6
  fx:     [7, 8],      // OT tracks 7-8
};
```

## Push / MIDI Controller Mapping

全スライダー・ボタンは Live のパラメーターとして登録済みなので、Push や他のコントローラーから MIDI マッピング可能。8パラメーターが Bank 0 に設定済み：

1. SceneMorph
2. FilterSweep
3. TrackLevel
4. MuteA (Drums)
5. MuteB (Bass)
6. MuteC (Synths)
7. MuteD (FX)
8. Pattern
