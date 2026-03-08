""" Loom — Octatrack MIDI CC Parameter Map

Complete CC mapping for Octatrack audio tracks (T1-T8). Source: OT manual Appendix C + midi.guide/d/elektron/octatrack/

OT sends/receives CC on the AUTO channel (ch11 in our setup). Track selection is done by MIDI channel or by the OT's current track focus. For per-track control, OT channels are: T1=ch1, T2=ch2, ... T8=ch8 (when MIDI tracks are configured) AUTO channel (ch11) = currently selected track

All values 0-127 unless noted. """

# \---------------------------------------------------------------------------

# Track-level controls (AUTO channel)

# \---------------------------------------------------------------------------

TRACK = { "level": 46, "cue\_level": 47, "crossfader": 48, # Scene A/B position "mute": 49, # 0=unmute, 1-127=mute "solo": 50, # momentary "cue": 51, # 0=off, 1-127=on "arm": 52, "recorder\_arm": 53, "note\_on": 59, # receive only }

# \---------------------------------------------------------------------------

# Playback (SRC) page — per audio track

# \---------------------------------------------------------------------------

SRC = { "pitch": 16, # -24..+24 semitones (mapped 0-127, 64=center) "pitch\_fine": 17, # fine tune "slice": 18, # slice number "start": 19, # sample start point "length": 20, # sample length "rate": 21, # playback rate "retrig": 22, # retrigger rate "retrig\_count": 23, # number of retriggers }

# \---------------------------------------------------------------------------

# AMP page

# \---------------------------------------------------------------------------

AMP = { "attack": 24, "hold": 25, "release": 26, "volume": 27, # track amplitude "balance": 28, # pan L-R "amp\_lfo": 29, # LFO depth for AMP }

# \---------------------------------------------------------------------------

# LFO page

# \---------------------------------------------------------------------------

LFO = { "lfo1\_speed": 102, "lfo1\_depth": 103, "lfo1\_dest": 104, # destination parameter "lfo1\_wave": 105, # TRI/SQR/SAW/RND/... "lfo2\_speed": 106, "lfo2\_depth": 107, "lfo2\_dest": 108, "lfo2\_wave": 109, "lfo3\_speed": 110, "lfo3\_depth": 111, "lfo3\_dest": 112, "lfo3\_wave": 113, }

# \---------------------------------------------------------------------------

# FX1 page (varies by selected effect)

# \---------------------------------------------------------------------------

FX1 = { "param1": 34, "param2": 35, "param3": 36, "param4": 37, "param5": 38, "param6": 39, "fx1\_lfo": 40, # LFO depth for FX1 }

# \---------------------------------------------------------------------------

# FX2 page (varies by selected effect)

# \---------------------------------------------------------------------------

FX2 = { "param1": 41, "param2": 42, "param3": 43, "param4": 44, "param5": 45, "fx2\_lfo": 56, # LFO depth for FX2 }

# \---------------------------------------------------------------------------

# Scene / Performance

# \---------------------------------------------------------------------------

SCENE = { "crossfader": 48, # 0=Scene A, 127=Scene B }

# \---------------------------------------------------------------------------

# Transport / Program Change

# \---------------------------------------------------------------------------

TRANSPORT = { "pattern\_change": -1, # Program Change message, not CC "tempo\_msb": -1, # NRPN, not simple CC }

# \---------------------------------------------------------------------------

# FX type names (for UI display, not CC values)

# \---------------------------------------------------------------------------

FX\_TYPES = \[ "None", "2-Band EQ", "DJ EQ", "Parametric EQ", "Filter (2-pole)", "Filter (Ladder)", "Comb Filter", "Phaser (Static)", "Phaser (Sweep)", "Flanger", "Chorus", "Spatializer", "Delay (1)", "Delay (2)", "Delay (3)", "Reverb (1)", "Reverb (2)", "Lo-Fi", "Compressor", "Dark Reverb", "Gatebox", \]

# \---------------------------------------------------------------------------

# Grouped lookup — flat dict of (page, name) → cc

# \---------------------------------------------------------------------------

ALL\_CC: dict\[tuple\[str, str\], int\] = {} for \_page\_name, \_page\_dict in \[ ("track", TRACK), ("src", SRC), ("amp", AMP), ("lfo", LFO), ("fx1", FX1), ("fx2", FX2), ("scene", SCENE), \]: for \_param\_name, \_cc in \_page\_dict.items(): if \_cc >= 0: ALL\_CC\[(\_page\_name, \_param\_name)\] = \_cc

# Reverse lookup: cc number → (page, name)

CC\_TO\_NAME: dict\[int, tuple\[str, str\]\] = {v: k for k, v in ALL\_CC.items()}

def describe(cc: int) -> str: """Human-readable name for a CC number.""" if cc in CC\_TO\_NAME: page, name = CC\_TO\_NAME\[cc\] return f"{page}.{name}" return f"CC{cc}"