{
    "patcher": {
        "fileversion": 1,
        "appversion": {
            "major": 9,
            "minor": 1,
            "revision": 2,
            "architecture": "x64",
            "modernui": 1
        },
        "classnamespace": "box",
        "rect": [ 306.0, 567.0, 900.0, 700.0 ],
        "openinpresentation": 1,
        "devicewidth": 740.0,
        "description": "Loom — Octatrack MIDI macro controller",
        "digest": "Loom Control Surface for Octatrack via MIDI CC",
        "tags": "Loom Octatrack MIDI macro",
        "boxes": [
            {
                "box": {
                    "id": "obj-node",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "patching_rect": [ 350.0, 500.0, 200.0, 22.0 ],
                    "saved_object_attributes": {
                        "autostart": 0,
                        "defer": 0,
                        "node_bin_path": "",
                        "npm_bin_path": "",
                        "watch": 0
                    },
                    "text": "node.script loom-bridge.js",
                    "textfile": {
                        "filename": "loom-bridge.js",
                        "flags": 0,
                        "embed": 0,
                        "autowatch": 1
                    }
                }
            },
            {
                "box": {
                    "id": "obj-route-status",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "patching_rect": [ 350.0, 540.0, 120.0, 22.0 ],
                    "text": "route status"
                }
            },
            {
                "box": {
                    "id": "obj-set-status",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 350.0, 570.0, 80.0, 22.0 ],
                    "text": "prepend set"
                }
            },
            {
                "box": {
                    "fontface": 1,
                    "fontsize": 16.0,
                    "id": "obj-title",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 15.0, 10.0, 200.0, 24.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 5.0, 120.0, 24.0 ],
                    "text": "LOOM",
                    "textcolor": [ 0.9, 0.9, 0.9, 1.0 ]
                }
            },
            {
                "box": {
                    "id": "obj-status",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 350.0, 600.0, 200.0, 20.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 130.0, 8.0, 150.0, 20.0 ],
                    "text": "disconnected",
                    "textcolor": [ 1.0, 0.4, 0.4, 1.0 ]
                }
            },
            {
                "box": {
                    "id": "obj-connect",
                    "maxclass": "live.text",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 30.0, 60.0, 80.0, 22.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 640.0, 5.0, 80.0, 22.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "Connect",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "Connect",
                            "parameter_type": 2
                        }
                    },
                    "text": "Connect",
                    "texton": "Connected",
                    "varname": "live.text"
                }
            },
            {
                "box": {
                    "id": "obj-prep-connect",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 30.0, 90.0, 120.0, 22.0 ],
                    "text": "prepend connect"
                }
            },
            {
                "box": {
                    "fontface": 1,
                    "id": "obj-morph-label",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 15.0, 120.0, 150.0, 20.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 35.0, 120.0, 20.0 ],
                    "text": "Scene Morph"
                }
            },
            {
                "box": {
                    "id": "obj-morph",
                    "maxclass": "live.slider",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "orientation": 1,
                    "outlettype": [ "", "float" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 15.0, 145.0, 300.0, 41.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 55.0, 720.0, 41.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_initial": [ 0.0 ],
                            "parameter_longname": "SceneMorph",
                            "parameter_modmode": 0,
                            "parameter_shortname": "SceneMorph",
                            "parameter_type": 0,
                            "parameter_unitstyle": 0
                        }
                    },
                    "varname": "live.slider"
                }
            },
            {
                "box": {
                    "id": "obj-prep-morph",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 15.0, 195.0, 140.0, 22.0 ],
                    "text": "prepend scene_morph"
                }
            },
            {
                "box": {
                    "fontface": 1,
                    "id": "obj-filter-label",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 15.0, 225.0, 150.0, 20.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 95.0, 120.0, 20.0 ],
                    "text": "Filter Sweep"
                }
            },
            {
                "box": {
                    "id": "obj-filter",
                    "maxclass": "live.slider",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "orientation": 1,
                    "outlettype": [ "", "float" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 15.0, 250.0, 300.0, 41.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 115.0, 720.0, 41.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_initial": [ 127.0 ],
                            "parameter_longname": "FilterSweep",
                            "parameter_modmode": 0,
                            "parameter_shortname": "FilterSweep",
                            "parameter_type": 0,
                            "parameter_unitstyle": 0
                        }
                    },
                    "varname": "live.slider[1]"
                }
            },
            {
                "box": {
                    "id": "obj-prep-filter",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 15.0, 300.0, 140.0, 22.0 ],
                    "text": "prepend filter_sweep"
                }
            },
            {
                "box": {
                    "fontface": 1,
                    "id": "obj-level-label",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 15.0, 330.0, 150.0, 20.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 155.0, 120.0, 20.0 ],
                    "text": "Track Level"
                }
            },
            {
                "box": {
                    "id": "obj-level",
                    "maxclass": "live.slider",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "orientation": 1,
                    "outlettype": [ "", "float" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 15.0, 355.0, 300.0, 41.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 175.0, 720.0, 41.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_initial": [ 100.0 ],
                            "parameter_longname": "TrackLevel",
                            "parameter_modmode": 0,
                            "parameter_shortname": "TrackLevel",
                            "parameter_type": 0,
                            "parameter_unitstyle": 0
                        }
                    },
                    "varname": "live.slider[2]"
                }
            },
            {
                "box": {
                    "id": "obj-prep-level",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 15.0, 405.0, 140.0, 22.0 ],
                    "text": "prepend track_level"
                }
            },
            {
                "box": {
                    "fontface": 1,
                    "id": "obj-mute-label",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 400.0, 60.0, 150.0, 20.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 215.0, 120.0, 20.0 ],
                    "text": "Mute Groups"
                }
            },
            {
                "box": {
                    "id": "obj-mute1",
                    "maxclass": "live.text",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 400.0, 90.0, 80.0, 30.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 237.0, 80.0, 30.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "MuteA",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "MuteA",
                            "parameter_type": 2
                        }
                    },
                    "text": "Drums",
                    "texton": "DRUMS",
                    "varname": "live.text[1]"
                }
            },
            {
                "box": {
                    "id": "obj-msg-mute1",
                    "maxclass": "message",
                    "numinlets": 2,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 400.0, 130.0, 90.0, 22.0 ],
                    "text": "mute_drums"
                }
            },
            {
                "box": {
                    "id": "obj-mute2",
                    "maxclass": "live.text",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 500.0, 90.0, 80.0, 30.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 100.0, 237.0, 80.0, 30.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "MuteB",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "MuteB",
                            "parameter_type": 2
                        }
                    },
                    "text": "Bass",
                    "texton": "BASS",
                    "varname": "live.text[2]"
                }
            },
            {
                "box": {
                    "id": "obj-msg-mute2",
                    "maxclass": "message",
                    "numinlets": 2,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 500.0, 130.0, 80.0, 22.0 ],
                    "text": "mute_bass"
                }
            },
            {
                "box": {
                    "id": "obj-mute3",
                    "maxclass": "live.text",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 600.0, 90.0, 80.0, 30.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 190.0, 237.0, 80.0, 30.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "MuteC",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "MuteC",
                            "parameter_type": 2
                        }
                    },
                    "text": "Synths",
                    "texton": "SYNTHS",
                    "varname": "live.text[3]"
                }
            },
            {
                "box": {
                    "id": "obj-msg-mute3",
                    "maxclass": "message",
                    "numinlets": 2,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 600.0, 130.0, 100.0, 22.0 ],
                    "text": "mute_synths"
                }
            },
            {
                "box": {
                    "id": "obj-mute4",
                    "maxclass": "live.text",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 700.0, 90.0, 80.0, 30.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 280.0, 237.0, 80.0, 30.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "MuteD",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "MuteD",
                            "parameter_type": 2
                        }
                    },
                    "text": "FX",
                    "texton": "FX",
                    "varname": "live.text[4]"
                }
            },
            {
                "box": {
                    "id": "obj-msg-mute4",
                    "maxclass": "message",
                    "numinlets": 2,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 700.0, 130.0, 70.0, 22.0 ],
                    "text": "mute_fx"
                }
            },
            {
                "box": {
                    "fontface": 1,
                    "id": "obj-pattern-label",
                    "maxclass": "comment",
                    "numinlets": 1,
                    "numoutlets": 0,
                    "patching_rect": [ 400.0, 170.0, 150.0, 20.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 10.0, 280.0, 80.0, 20.0 ],
                    "text": "Pattern"
                }
            },
            {
                "box": {
                    "id": "obj-pattern-num",
                    "maxclass": "live.numbox",
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "float" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 400.0, 200.0, 50.0, 15.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 80.0, 278.0, 50.0, 15.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_initial": [ 0.0 ],
                            "parameter_longname": "Pattern",
                            "parameter_modmode": 0,
                            "parameter_shortname": "Pattern",
                            "parameter_type": 1,
                            "parameter_unitstyle": 0
                        }
                    },
                    "varname": "live.numbox"
                }
            },
            {
                "box": {
                    "id": "obj-trans-cut",
                    "maxclass": "live.text",
                    "mode": 0,
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 460.0, 200.0, 60.0, 22.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 140.0, 278.0, 60.0, 22.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "TransCut",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "TransCut",
                            "parameter_type": 2
                        }
                    },
                    "text": "Cut",
                    "texton": "Cut",
                    "varname": "live.text[5]"
                }
            },
            {
                "box": {
                    "id": "obj-prep-cut",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 460.0, 230.0, 120.0, 22.0 ],
                    "text": "prepend pattern_cut"
                }
            },
            {
                "box": {
                    "id": "obj-trans-fade",
                    "maxclass": "live.text",
                    "mode": 0,
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 590.0, 200.0, 60.0, 22.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 210.0, 278.0, 60.0, 22.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "TransFade",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "TransFade",
                            "parameter_type": 2
                        }
                    },
                    "text": "Fade",
                    "texton": "Fade",
                    "varname": "live.text[6]"
                }
            },
            {
                "box": {
                    "id": "obj-prep-fade",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 590.0, 230.0, 130.0, 22.0 ],
                    "text": "prepend pattern_fade"
                }
            },
            {
                "box": {
                    "id": "obj-trans-filter",
                    "maxclass": "live.text",
                    "mode": 0,
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 730.0, 200.0, 60.0, 22.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 280.0, 278.0, 60.0, 22.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "TransFilter",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "TransFilter",
                            "parameter_type": 2
                        }
                    },
                    "text": "Filter",
                    "texton": "Filter",
                    "varname": "live.text[7]"
                }
            },
            {
                "box": {
                    "id": "obj-prep-transfilter",
                    "maxclass": "newobj",
                    "numinlets": 1,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 730.0, 230.0, 140.0, 22.0 ],
                    "text": "prepend pattern_filter"
                }
            },
            {
                "box": {
                    "id": "obj-pattern-val",
                    "maxclass": "newobj",
                    "numinlets": 2,
                    "numoutlets": 1,
                    "outlettype": [ "int" ],
                    "patching_rect": [ 400.0, 260.0, 40.0, 22.0 ],
                    "text": "i"
                }
            },
            {
                "box": {
                    "id": "obj-snapshot",
                    "maxclass": "live.text",
                    "mode": 0,
                    "numinlets": 1,
                    "numoutlets": 2,
                    "outlettype": [ "", "" ],
                    "parameter_enable": 1,
                    "patching_rect": [ 400.0, 310.0, 120.0, 30.0 ],
                    "presentation": 1,
                    "presentation_rect": [ 600.0, 275.0, 120.0, 28.0 ],
                    "saved_attribute_attributes": {
                        "valueof": {
                            "parameter_enum": [ "val1", "val2" ],
                            "parameter_longname": "Snapshot",
                            "parameter_mmax": 1,
                            "parameter_modmode": 0,
                            "parameter_shortname": "Snapshot",
                            "parameter_type": 2
                        }
                    },
                    "text": "Save Snapshot",
                    "texton": "Saved!",
                    "varname": "live.text[8]"
                }
            },
            {
                "box": {
                    "id": "obj-msg-snapshot",
                    "maxclass": "message",
                    "numinlets": 2,
                    "numoutlets": 1,
                    "outlettype": [ "" ],
                    "patching_rect": [ 400.0, 350.0, 80.0, 22.0 ],
                    "text": "snapshot"
                }
            }
        ],
        "lines": [
            {
                "patchline": {
                    "source": [ "obj-connect", 0 ],
                    "destination": [ "obj-prep-connect", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-connect", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-morph", 0 ],
                    "destination": [ "obj-prep-morph", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-morph", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-filter", 0 ],
                    "destination": [ "obj-prep-filter", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-filter", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-level", 0 ],
                    "destination": [ "obj-prep-level", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-level", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-mute1", 0 ],
                    "destination": [ "obj-msg-mute1", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-msg-mute1", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-mute2", 0 ],
                    "destination": [ "obj-msg-mute2", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-msg-mute2", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-mute3", 0 ],
                    "destination": [ "obj-msg-mute3", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-msg-mute3", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-mute4", 0 ],
                    "destination": [ "obj-msg-mute4", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-msg-mute4", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-pattern-num", 0 ],
                    "destination": [ "obj-pattern-val", 1 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-trans-cut", 0 ],
                    "destination": [ "obj-pattern-val", 0 ],
                    "order": 1
                }
            },
            {
                "patchline": {
                    "source": [ "obj-trans-cut", 0 ],
                    "destination": [ "obj-prep-cut", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-pattern-val", 0 ],
                    "destination": [ "obj-prep-cut", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-cut", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-trans-fade", 0 ],
                    "destination": [ "obj-prep-fade", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-fade", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-trans-filter", 0 ],
                    "destination": [ "obj-prep-transfilter", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-prep-transfilter", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-snapshot", 0 ],
                    "destination": [ "obj-msg-snapshot", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-msg-snapshot", 0 ],
                    "destination": [ "obj-node", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-node", 0 ],
                    "destination": [ "obj-route-status", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-route-status", 0 ],
                    "destination": [ "obj-set-status", 0 ],
                    "order": 0
                }
            },
            {
                "patchline": {
                    "source": [ "obj-set-status", 0 ],
                    "destination": [ "obj-status", 0 ],
                    "order": 0
                }
            }
        ],
        "parameters": {
            "obj-connect": [ "Connect", "Connect", 0 ],
            "obj-filter": [ "FilterSweep", "FilterSweep", 0 ],
            "obj-level": [ "TrackLevel", "TrackLevel", 0 ],
            "obj-morph": [ "SceneMorph", "SceneMorph", 0 ],
            "obj-mute1": [ "MuteA", "MuteA", 0 ],
            "obj-mute2": [ "MuteB", "MuteB", 0 ],
            "obj-mute3": [ "MuteC", "MuteC", 0 ],
            "obj-mute4": [ "MuteD", "MuteD", 0 ],
            "obj-pattern-num": [ "Pattern", "Pattern", 0 ],
            "obj-snapshot": [ "Snapshot", "Snapshot", 0 ],
            "obj-trans-cut": [ "TransCut", "TransCut", 0 ],
            "obj-trans-fade": [ "TransFade", "TransFade", 0 ],
            "obj-trans-filter": [ "TransFilter", "TransFilter", 0 ],
            "parameterbanks": {
                "0": {
                    "index": 0,
                    "name": "Loom",
                    "parameters": [ "SceneMorph", "FilterSweep", "TrackLevel", "MuteA", "MuteB", "MuteC", "MuteD", "Pattern" ],
                    "buttons": [ "-", "-", "-", "-", "-", "-", "-", "-" ]
                }
            },
            "inherited_shortname": 1
        },
        "autosave": 0
    }
}
