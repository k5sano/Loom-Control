use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, widgets, EguiState};
use std::io::Write as IoWrite;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// GUI State
// ---------------------------------------------------------------------------

struct GuiState {
    status_msg: String,
    status_time: Instant,
    preset_name: String,
    pending_image: Option<egui::ColorImage>,
    image_path: String,
}

impl Default for GuiState {
    fn default() -> Self {
        Self {
            status_msg: String::new(),
            status_time: Instant::now(),
            preset_name: String::new(),
            pending_image: None,
            image_path: String::new(),
        }
    }
}

impl GuiState {
    fn set_msg(&mut self, msg: &str) {
        self.status_msg = msg.to_string();
        self.status_time = Instant::now();
    }

    fn current_msg(&self) -> &str {
        if self.status_time.elapsed() < Duration::from_secs(3) {
            &self.status_msg
        } else {
            ""
        }
    }
}

// ---------------------------------------------------------------------------
// Image helpers
// ---------------------------------------------------------------------------

fn load_image_from_path(path: &str) -> Option<egui::ColorImage> {
    let img = image::open(path).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = img.into_raw();
    let pixels: Vec<egui::Color32> = pixels
        .chunks_exact(4)
        .map(|c| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
        .collect();
    Some(egui::ColorImage { size, pixels })
}

fn pick_image_file() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("osascript")
            .arg("-e")
            .arg("POSIX path of (choose file of type {\"public.image\"})")
            .output()
            .ok()?;
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() {
                return Some(path);
            }
        }
        None
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

// ---------------------------------------------------------------------------
// Preset save/load
// ---------------------------------------------------------------------------

fn preset_dir() -> std::path::PathBuf {
    let mut dir = dirs::data_local_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
    dir.push("LoomControl");
    dir.push("presets");
    std::fs::create_dir_all(&dir).ok();
    dir
}

fn collect_preset(params: &LoomParams) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    map.insert("scene_a".into(), params.scene_a.value().into());
    map.insert("scene_b".into(), params.scene_b.value().into());
    map.insert("scene_morph".into(), params.scene_morph.value().into());
    map.insert("filter_sweep".into(), params.filter_sweep.value().into());
    map.insert("track_level".into(), params.track_level.value().into());
    map.insert("pattern".into(), params.pattern.value().into());
    map.insert("track_channel".into(), params.track_channel.value().into());
    for i in 0..8usize {
        map.insert(format!("ch_mute_{}", i + 1), params.ch_mute(i).value().into());
    }
    for ti in 0..8usize {
        let track = params.track(ti);
        let vals = track.all_values();
        let arr: Vec<serde_json::Value> = vals.iter().map(|v| (*v).into()).collect();
        map.insert(format!("track_{}", ti + 1), serde_json::Value::Array(arr));
    }
    serde_json::Value::Object(map)
}

fn apply_preset(params: &LoomParams, setter: &ParamSetter, data: &serde_json::Value) {
    macro_rules! set_int {
        ($key:expr, $param:expr) => {
            if let Some(v) = data.get($key).and_then(|v| v.as_i64()) {
                setter.begin_set_parameter($param);
                setter.set_parameter($param, v as i32);
                setter.end_set_parameter($param);
            }
        };
    }
    set_int!("scene_a", &params.scene_a);
    set_int!("scene_b", &params.scene_b);
    set_int!("scene_morph", &params.scene_morph);
    set_int!("filter_sweep", &params.filter_sweep);
    set_int!("track_level", &params.track_level);
    set_int!("pattern", &params.pattern);
    set_int!("track_channel", &params.track_channel);

    for i in 0..8usize {
        if let Some(v) = data.get(&format!("ch_mute_{}", i + 1)).and_then(|v| v.as_bool()) {
            let p = params.ch_mute(i);
            setter.begin_set_parameter(p);
            setter.set_parameter(p, v);
            setter.end_set_parameter(p);
        }
    }
    for ti in 0..8usize {
        if let Some(arr) = data.get(&format!("track_{}", ti + 1)).and_then(|v| v.as_array()) {
            let track = params.track(ti);
            let sections: [&Section6Params; 5] =
                [&track.src, &track.amp, &track.lfo, &track.fx1, &track.fx2];
            for (idx, val) in arr.iter().enumerate() {
                if let Some(v) = val.as_i64() {
                    let sec_idx = idx / 6;
                    let param_idx = idx % 6;
                    if sec_idx < 5 {
                        let p = sections[sec_idx].param_at(param_idx);
                        setter.begin_set_parameter(p);
                        setter.set_parameter(p, v as i32);
                        setter.end_set_parameter(p);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// OT CC Map (from manual Appendix C.2)
// ---------------------------------------------------------------------------

const SRC_CCS: [(&str, i32); 6] = [
    ("Param1", 16), ("Param2", 17), ("Param3", 18),
    ("Param4", 19), ("Param5", 20), ("Param6", 21),
];
const AMP_CCS: [(&str, i32); 6] = [
    ("Attack", 22), ("Hold", 23), ("Release", 24),
    ("Volume", 25), ("Balance", 26), ("Param6", 27),
];
const LFO_CCS: [(&str, i32); 6] = [
    ("Speed 1", 28), ("Speed 2", 29), ("Speed 3", 30),
    ("Depth 1", 31), ("Depth 2", 32), ("Depth 3", 33),
];
const FX1_CCS: [(&str, i32); 6] = [
    ("Param1", 34), ("Param2", 35), ("Param3", 36),
    ("Param4", 37), ("Param5", 38), ("Param6", 39),
];
const FX2_CCS: [(&str, i32); 6] = [
    ("Param1", 40), ("Param2", 41), ("Param3", 42),
    ("Param4", 43), ("Param5", 44), ("Param6", 45),
];

const PARAMS_PER_TRACK: usize = 30;

fn all_ccs() -> [i32; PARAMS_PER_TRACK] {
    let mut out = [0i32; PARAMS_PER_TRACK];
    let mut i = 0;
    for section in [&SRC_CCS, &AMP_CCS, &LFO_CCS, &FX1_CCS, &FX2_CCS] {
        for &(_, cc) in section { out[i] = cc; i += 1; }
    }
    out
}

// ---------------------------------------------------------------------------
// TCP Client
// ---------------------------------------------------------------------------

struct TcpClient {
    stream: Option<TcpStream>,
    connected: Arc<AtomicBool>,
    last_send: std::collections::HashMap<String, Instant>,
    status_text: Arc<Mutex<String>>,
}

const THROTTLE_MS: u64 = 20;

impl TcpClient {
    fn new(connected: Arc<AtomicBool>, status_text: Arc<Mutex<String>>) -> Self {
        Self { stream: None, connected, last_send: std::collections::HashMap::new(), status_text }
    }

    fn connect(&mut self) {
        self.disconnect();
        match TcpStream::connect_timeout(&"127.0.0.1:9100".parse().unwrap(), Duration::from_secs(2)) {
            Ok(stream) => {
                stream.set_nonblocking(true).ok();
                self.stream = Some(stream);
                self.connected.store(true, Ordering::Relaxed);
                self.set_status("connected");
            }
            Err(e) => {
                self.set_status(&format!("error: {e}"));
                self.connected.store(false, Ordering::Relaxed);
            }
        }
    }

    fn disconnect(&mut self) {
        if let Some(stream) = self.stream.take() { drop(stream); }
        self.connected.store(false, Ordering::Relaxed);
        self.set_status("disconnected");
    }

    fn send(&mut self, value: serde_json::Value) {
        if let Some(ref mut stream) = self.stream {
            let mut payload = serde_json::to_string(&value).unwrap();
            payload.push('\n');
            if stream.write_all(payload.as_bytes()).is_err() { self.disconnect(); }
        }
    }

    fn send_throttled(&mut self, key: &str, value: serde_json::Value) {
        let now = Instant::now();
        if let Some(last) = self.last_send.get(key) {
            if now.duration_since(*last) < Duration::from_millis(THROTTLE_MS) { return; }
        }
        self.last_send.insert(key.to_string(), now);
        self.send(value);
    }

    fn set_status(&self, s: &str) {
        if let Ok(mut status) = self.status_text.lock() { *status = s.to_string(); }
    }

    fn poll_responses(&mut self) {
        if let Some(ref mut stream) = self.stream {
            let mut buf = [0u8; 4096];
            match std::io::Read::read(stream, &mut buf) {
                Ok(0) => self.disconnect(),
                Ok(_) => {}
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => self.disconnect(),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Params
// ---------------------------------------------------------------------------

macro_rules! int127 {
    ($name:expr) => { IntParam::new($name, 0, IntRange::Linear { min: 0, max: 127 }) };
}

#[derive(Params)]
struct Section6Params {
    #[id = "p1"] p1: IntParam, #[id = "p2"] p2: IntParam, #[id = "p3"] p3: IntParam,
    #[id = "p4"] p4: IntParam, #[id = "p5"] p5: IntParam, #[id = "p6"] p6: IntParam,
}

impl Section6Params {
    fn new(prefix: &str, section: &str, labels: &[(&str, i32); 6]) -> Self {
        Self {
            p1: int127!(&format!("{prefix} {section} {}", labels[0].0)),
            p2: int127!(&format!("{prefix} {section} {}", labels[1].0)),
            p3: int127!(&format!("{prefix} {section} {}", labels[2].0)),
            p4: int127!(&format!("{prefix} {section} {}", labels[3].0)),
            p5: int127!(&format!("{prefix} {section} {}", labels[4].0)),
            p6: int127!(&format!("{prefix} {section} {}", labels[5].0)),
        }
    }
    fn values(&self) -> [i32; 6] {
        [self.p1.value(), self.p2.value(), self.p3.value(),
         self.p4.value(), self.p5.value(), self.p6.value()]
    }
    fn param_at(&self, i: usize) -> &IntParam {
        match i { 0 => &self.p1, 1 => &self.p2, 2 => &self.p3, 3 => &self.p4, 4 => &self.p5, _ => &self.p6 }
    }
}

#[derive(Params)]
struct TrackParams {
    #[nested(id_prefix = "src_", group = "SRC")] src: Section6Params,
    #[nested(id_prefix = "amp_", group = "AMP")] amp: Section6Params,
    #[nested(id_prefix = "lfo_", group = "LFO")] lfo: Section6Params,
    #[nested(id_prefix = "fx1_", group = "FX1")] fx1: Section6Params,
    #[nested(id_prefix = "fx2_", group = "FX2")] fx2: Section6Params,
}

impl TrackParams {
    fn new(prefix: &str) -> Self {
        Self {
            src: Section6Params::new(prefix, "SRC", &SRC_CCS),
            amp: Section6Params::new(prefix, "AMP", &AMP_CCS),
            lfo: Section6Params::new(prefix, "LFO", &LFO_CCS),
            fx1: Section6Params::new(prefix, "FX1", &FX1_CCS),
            fx2: Section6Params::new(prefix, "FX2", &FX2_CCS),
        }
    }
    fn all_values(&self) -> [i32; PARAMS_PER_TRACK] {
        let mut out = [0i32; PARAMS_PER_TRACK];
        let mut i = 0;
        for vals in [self.src.values(), self.amp.values(), self.lfo.values(), self.fx1.values(), self.fx2.values()] {
            for v in vals { out[i] = v; i += 1; }
        }
        out
    }
    fn section(&self, sec: Section) -> &Section6Params {
        match sec {
            Section::Src => &self.src, Section::Amp => &self.amp, Section::Lfo => &self.lfo,
            Section::Fx1 => &self.fx1, Section::Fx2 => &self.fx2, _ => unreachable!(),
        }
    }
}

#[derive(Params)]
struct LoomParams {
    #[persist = "editor-state"] editor_state: Arc<EguiState>,
    #[id = "scene_a"] scene_a: IntParam,
    #[id = "scene_b"] scene_b: IntParam,
    #[id = "scene_morph"] scene_morph: IntParam,
    #[id = "filter_sweep"] filter_sweep: IntParam,
    #[id = "track_level"] track_level: IntParam,
    #[id = "ch_mute_1"] ch_mute_1: BoolParam, #[id = "ch_mute_2"] ch_mute_2: BoolParam,
    #[id = "ch_mute_3"] ch_mute_3: BoolParam, #[id = "ch_mute_4"] ch_mute_4: BoolParam,
    #[id = "ch_mute_5"] ch_mute_5: BoolParam, #[id = "ch_mute_6"] ch_mute_6: BoolParam,
    #[id = "ch_mute_7"] ch_mute_7: BoolParam, #[id = "ch_mute_8"] ch_mute_8: BoolParam,
    #[id = "pattern"] pattern: IntParam,
    #[id = "track_channel"] track_channel: IntParam,
    #[id = "connect"] connect: BoolParam,
    #[nested(id_prefix = "t1_", group = "Track 1")] t1: TrackParams,
    #[nested(id_prefix = "t2_", group = "Track 2")] t2: TrackParams,
    #[nested(id_prefix = "t3_", group = "Track 3")] t3: TrackParams,
    #[nested(id_prefix = "t4_", group = "Track 4")] t4: TrackParams,
    #[nested(id_prefix = "t5_", group = "Track 5")] t5: TrackParams,
    #[nested(id_prefix = "t6_", group = "Track 6")] t6: TrackParams,
    #[nested(id_prefix = "t7_", group = "Track 7")] t7: TrackParams,
    #[nested(id_prefix = "t8_", group = "Track 8")] t8: TrackParams,
}

impl LoomParams {
    fn track(&self, idx: usize) -> &TrackParams {
        match idx { 0=>&self.t1, 1=>&self.t2, 2=>&self.t3, 3=>&self.t4, 4=>&self.t5, 5=>&self.t6, 6=>&self.t7, _=>&self.t8 }
    }
    fn ch_mute(&self, idx: usize) -> &BoolParam {
        match idx { 0=>&self.ch_mute_1, 1=>&self.ch_mute_2, 2=>&self.ch_mute_3, 3=>&self.ch_mute_4, 4=>&self.ch_mute_5, 5=>&self.ch_mute_6, 6=>&self.ch_mute_7, _=>&self.ch_mute_8 }
    }
}

impl Default for LoomParams {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(690, 930),
            scene_a: IntParam::new("Scene A", 0, IntRange::Linear { min: 0, max: 127 }),
            scene_b: IntParam::new("Scene B", 0, IntRange::Linear { min: 0, max: 127 }),
            scene_morph: IntParam::new("Scene Morph", 0, IntRange::Linear { min: 0, max: 127 }),
            filter_sweep: IntParam::new("Filter Sweep", 0, IntRange::Linear { min: 0, max: 127 }),
            track_level: IntParam::new("Track Level", 100, IntRange::Linear { min: 0, max: 127 }),
            ch_mute_1: BoolParam::new("Mute T1", false), ch_mute_2: BoolParam::new("Mute T2", false),
            ch_mute_3: BoolParam::new("Mute T3", false), ch_mute_4: BoolParam::new("Mute T4", false),
            ch_mute_5: BoolParam::new("Mute T5", false), ch_mute_6: BoolParam::new("Mute T6", false),
            ch_mute_7: BoolParam::new("Mute T7", false), ch_mute_8: BoolParam::new("Mute T8", false),
            pattern: IntParam::new("Pattern", 0, IntRange::Linear { min: 0, max: 127 }),
            track_channel: IntParam::new("Track Channel", 8, IntRange::Linear { min: 1, max: 8 }),
            connect: BoolParam::new("Connect", false),
            t1: TrackParams::new("T1"), t2: TrackParams::new("T2"), t3: TrackParams::new("T3"), t4: TrackParams::new("T4"),
            t5: TrackParams::new("T5"), t6: TrackParams::new("T6"), t7: TrackParams::new("T7"), t8: TrackParams::new("T8"),
        }
    }
}

// ---------------------------------------------------------------------------
// GUI sections
// ---------------------------------------------------------------------------

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section { Global = 0, Src = 1, Amp = 2, Lfo = 3, Fx1 = 4, Fx2 = 5 }

impl Section {
    fn label(self) -> &'static str {
        match self { Self::Global=>"Global", Self::Src=>"SRC", Self::Amp=>"AMP", Self::Lfo=>"LFO", Self::Fx1=>"FX1", Self::Fx2=>"FX2" }
    }
    fn ccs(self) -> &'static [(&'static str, i32); 6] {
        match self { Self::Src=>&SRC_CCS, Self::Amp=>&AMP_CCS, Self::Lfo=>&LFO_CCS, Self::Fx1=>&FX1_CCS, Self::Fx2=>&FX2_CCS, Self::Global=>unreachable!() }
    }
}

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

struct LoomControl {
    params: Arc<LoomParams>,
    tcp: Arc<Mutex<TcpClient>>,
    connected: Arc<AtomicBool>,
    status_text: Arc<Mutex<String>>,
    gui_section: Arc<AtomicU8>,
    gui_track: Arc<AtomicU8>,
    prev_scene_a: i32, prev_scene_b: i32, prev_scene_morph: i32,
    prev_filter_sweep: i32, prev_track_level: i32,
    prev_ch_mutes: [bool; 8], prev_connect: bool,
    prev_tracks: [[i32; PARAMS_PER_TRACK]; 8],
    cc_map: [i32; PARAMS_PER_TRACK],
}

impl Default for LoomControl {
    fn default() -> Self {
        let connected = Arc::new(AtomicBool::new(false));
        let status_text = Arc::new(Mutex::new("disconnected".to_string()));
        let tcp = Arc::new(Mutex::new(TcpClient::new(connected.clone(), status_text.clone())));
        Self {
            params: Arc::new(LoomParams::default()), tcp, connected, status_text,
            gui_section: Arc::new(AtomicU8::new(0)), gui_track: Arc::new(AtomicU8::new(0)),
            prev_scene_a: 0, prev_scene_b: 0, prev_scene_morph: 0,
            prev_filter_sweep: 0, prev_track_level: 100,
            prev_ch_mutes: [false; 8], prev_connect: false,
            prev_tracks: [[0; PARAMS_PER_TRACK]; 8], cc_map: all_ccs(),
        }
    }
}

fn mute_button(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let color = if active { egui::Color32::from_rgb(220, 60, 60) } else { egui::Color32::from_rgb(80, 80, 80) };
    ui.add(egui::Button::new(egui::RichText::new(label).color(egui::Color32::WHITE).size(11.0)).fill(color).min_size(egui::vec2(44.0, 26.0))).clicked()
}

// ---------------------------------------------------------------------------
// Plugin impl
// ---------------------------------------------------------------------------

impl Plugin for LoomControl {
    const NAME: &'static str = "Loom Control";
    const VENDOR: &'static str = "k5sano";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> { self.params.clone() }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let connected = self.connected.clone();
        let status_text = self.status_text.clone();
        let tcp = self.tcp.clone();
        let gui_track = self.gui_track.clone();
        let gui_state = Arc::new(Mutex::new(GuiState::default()));
        let bg_texture: Arc<Mutex<Option<egui::TextureHandle>>> = Arc::new(Mutex::new(None));

        create_egui_editor(
            self.params.editor_state.clone(),
            (),
            |_, _| {},
            move |egui_ctx, setter, _state| {
                // Load pending image as texture
                {
                    let pending = gui_state.lock().ok().and_then(|mut g| g.pending_image.take());
                    if let Some(color_image) = pending {
                        let tex = egui_ctx.load_texture("bg_image", color_image, egui::TextureOptions::LINEAR);
                        if let Ok(mut t) = bg_texture.lock() { *t = Some(tex); }
                    }
                }

                // Paint background image at 40% opacity
                if let Ok(t) = bg_texture.lock() {
                    if let Some(ref tex) = *t {
                        let rect = egui_ctx.screen_rect();
                        let painter = egui_ctx.layer_painter(egui::LayerId::background());
                        painter.image(tex.id(), rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 102));
                    }
                }

                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(egui::Color32::from_rgba_unmultiplied(30, 30, 30, 200)))
                    .show(egui_ctx, |ui| {
                    ui.heading("Loom Control");

                    // Preset row
                    ui.horizontal(|ui| {
                        ui.label("Preset:");
                        if let Ok(mut g) = gui_state.lock() {
                            ui.add(egui::TextEdit::singleline(&mut g.preset_name).hint_text("preset name").desired_width(120.0));
                        }
                        if ui.button("Save").clicked() {
                            let raw_name = gui_state.lock().map(|g| g.preset_name.trim().to_string()).unwrap_or_default();
                            let file_name = if raw_name.is_empty() { format!("preset_{}", chrono_like_timestamp()) } else { raw_name.replace(' ', "_") };
                            let data = collect_preset(&params);
                            let full_name = format!("{file_name}.json");
                            let path = preset_dir().join(&full_name);
                            if let Ok(json) = serde_json::to_string_pretty(&data) {
                                if std::fs::write(&path, json).is_ok() {
                                    if let Ok(mut g) = gui_state.lock() { g.set_msg(&format!("Saved: {full_name}")); }
                                }
                            }
                        }
                        let preset_list: Vec<(String, std::path::PathBuf)> = preset_dir().read_dir().ok()
                            .map(|entries| {
                                let mut files: Vec<_> = entries.filter_map(|e| e.ok())
                                    .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
                                    .map(|e| { let name = e.path().file_stem().unwrap_or_default().to_string_lossy().to_string(); (name, e.path()) })
                                    .collect();
                                files.sort_by(|a, b| b.0.cmp(&a.0));
                                files
                            }).unwrap_or_default();
                        if !preset_list.is_empty() {
                            egui::ComboBox::from_id_salt("preset_load").selected_text("Load...").width(140.0).show_ui(ui, |ui| {
                                for (name, path) in &preset_list {
                                    if ui.selectable_label(false, name).clicked() {
                                        if let Ok(content) = std::fs::read_to_string(path) {
                                            if let Ok(data) = serde_json::from_str::<serde_json::Value>(&content) {
                                                apply_preset(&params, setter, &data);
                                                if let Ok(mut g) = gui_state.lock() { g.preset_name = name.clone(); g.set_msg(&format!("Loaded: {name}")); }
                                            }
                                        }
                                    }
                                }
                            });
                        }
                        if ui.button("Folder").clicked() {
                            #[cfg(target_os = "macos")]
                            { std::process::Command::new("open").arg(preset_dir()).spawn().ok(); }
                            #[cfg(target_os = "windows")]
                            { std::process::Command::new("explorer").arg(preset_dir()).spawn().ok(); }
                            #[cfg(target_os = "linux")]
                            { std::process::Command::new("xdg-open").arg(preset_dir()).spawn().ok(); }
                        }
                        if ui.button("Image").clicked() {
                            if let Some(path) = pick_image_file() {
                                if let Some(img) = load_image_from_path(&path) {
                                    if let Ok(mut g) = gui_state.lock() {
                                        g.pending_image = Some(img);
                                        g.image_path = path.clone();
                                        g.set_msg(&format!("Image: {}", path.rsplit('/').next().unwrap_or(&path)));
                                    }
                                }
                            }
                        }
                    });

                    // Status message
                    {
                        let msg = gui_state.lock().map(|g| g.current_msg().to_string()).unwrap_or_default();
                        if !msg.is_empty() { ui.colored_label(egui::Color32::from_rgb(100, 200, 100), &msg); }
                    }

                    // Connection status
                    let is_connected = connected.load(Ordering::Relaxed);
                    let status = status_text.lock().map(|s| s.clone()).unwrap_or_default();
                    ui.horizontal(|ui| {
                        let color = if is_connected { egui::Color32::from_rgb(0, 200, 0) } else { egui::Color32::from_rgb(200, 0, 0) };
                        ui.colored_label(color, format!("● {status}"));
                    });

                    ui.separator();

                    // Content: scrollable
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        draw_global_section(ui, setter, &params, &tcp);

                        ui.separator();

                        // Track ARM (exclusive selection)
                        ui.label("Track ARM");
                        let cur_track = gui_track.load(Ordering::Relaxed);
                        ui.horizontal_wrapped(|ui| {
                            for i in 0u8..8 {
                                let label = format!("T{}", i + 1);
                                let active = cur_track == i;
                                let color = if active { egui::Color32::from_rgb(200, 140, 40) } else { egui::Color32::from_rgb(60, 60, 60) };
                                if ui.add(egui::Button::new(egui::RichText::new(&label).color(egui::Color32::WHITE).size(11.0)).fill(color).min_size(egui::vec2(44.0, 26.0))).clicked() {
                                    gui_track.store(i, Ordering::Relaxed);
                                    // OT active track selection: reset to T1 (7x up), then go down
                                    if let Ok(mut tcp) = tcp.lock() {
                                        for _ in 0..7 {
                                            tcp.send(serde_json::json!({"type":"note_on","channel":11,"note":68,"velocity":127}));
                                            tcp.send(serde_json::json!({"type":"note_off","channel":11,"note":68}));
                                        }
                                        for _ in 0..i {
                                            tcp.send(serde_json::json!({"type":"note_on","channel":11,"note":69,"velocity":127}));
                                            tcp.send(serde_json::json!({"type":"note_off","channel":11,"note":69}));
                                        }
                                    }
                                }
                            }
                        });

                        ui.separator();

                        // All sections for selected track (2 columns)
                        let track = params.track(cur_track as usize);
                        draw_all_track_sections(ui, setter, track);
                    });
                });
            },
        )
    }

    fn initialize(&mut self, _: &AudioIOLayout, _: &BufferConfig, _: &mut impl InitContext<Self>) -> bool { true }

    fn process(&mut self, _buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        while let Some(event) = context.next_event() {
            if self.connected.load(Ordering::Relaxed) {
                let ch = self.params.track_channel.value();
                match event {
                    NoteEvent::NoteOn { note, velocity, .. } => {
                        if let Ok(mut tcp) = self.tcp.lock() {
                            tcp.send(serde_json::json!({"type":"note_on","channel":ch,"note":note,"velocity":(velocity*127.0).round() as i32}));
                        }
                    }
                    NoteEvent::NoteOff { note, .. } => {
                        if let Ok(mut tcp) = self.tcp.lock() {
                            tcp.send(serde_json::json!({"type":"note_off","channel":ch,"note":note}));
                        }
                    }
                    _ => {}
                }
            }
        }

        let connect_val = self.params.connect.value();
        if connect_val != self.prev_connect {
            self.prev_connect = connect_val;
            if let Ok(mut tcp) = self.tcp.lock() {
                if connect_val { tcp.connect(); } else { tcp.disconnect(); }
            }
        }

        if !self.connected.load(Ordering::Relaxed) { return ProcessStatus::Normal; }

        macro_rules! send_if_changed {
            ($cur:expr, $prev:expr, $key:expr, $json:expr) => {
                if $cur != $prev { $prev = $cur; if let Ok(mut tcp) = self.tcp.lock() { tcp.send_throttled($key, $json); } }
            };
        }
        let sa = self.params.scene_a.value();
        send_if_changed!(sa, self.prev_scene_a, "scene_a", serde_json::json!({"type":"cc","channel":11,"cc":55,"value":sa}));
        let sb = self.params.scene_b.value();
        send_if_changed!(sb, self.prev_scene_b, "scene_b", serde_json::json!({"type":"cc","channel":11,"cc":56,"value":sb}));
        let sm = self.params.scene_morph.value();
        send_if_changed!(sm, self.prev_scene_morph, "scene_morph", serde_json::json!({"type":"macro","macro":"scene_morph","position":sm}));
        let fs = self.params.filter_sweep.value();
        send_if_changed!(fs, self.prev_filter_sweep, "filter_sweep", serde_json::json!({"type":"macro","macro":"filter_sweep","tracks":[1,2,3,4,5,6,7,8],"value":fs}));
        let tl = self.params.track_level.value();
        send_if_changed!(tl, self.prev_track_level, "track_level", serde_json::json!({"type":"cc","channel":11,"cc":46,"value":tl}));

        for i in 0..8 {
            let v = self.params.ch_mute(i).value();
            if v != self.prev_ch_mutes[i] {
                self.prev_ch_mutes[i] = v;
                let val = if v { 127 } else { 0 };
                if let Ok(mut tcp) = self.tcp.lock() { tcp.send(serde_json::json!({"type":"cc","channel":(i+1),"cc":49,"value":val})); }
            }
        }

        for i in 0..8 {
            send_track_changes(&self.tcp, &self.cc_map, (i + 1) as i32, self.params.track(i), &mut self.prev_tracks[i]);
        }

        if let Ok(mut tcp) = self.tcp.lock() { tcp.poll_responses(); }
        ProcessStatus::Normal
    }
}

fn send_track_changes(tcp: &Arc<Mutex<TcpClient>>, cc_map: &[i32; PARAMS_PER_TRACK], channel: i32, track: &TrackParams, prev: &mut [i32; PARAMS_PER_TRACK]) {
    let vals = track.all_values();
    for i in 0..PARAMS_PER_TRACK {
        if vals[i] != prev[i] {
            prev[i] = vals[i];
            let cc = cc_map[i];
            let key = format!("t{channel}_cc{cc}");
            if let Ok(mut tcp) = tcp.lock() { tcp.send_throttled(&key, serde_json::json!({"type":"cc","channel":channel,"cc":cc,"value":vals[i]})); }
        }
    }
}

// ---------------------------------------------------------------------------
// GUI draw functions
// ---------------------------------------------------------------------------

fn draw_global_section(ui: &mut egui::Ui, setter: &ParamSetter, params: &LoomParams, tcp: &Arc<Mutex<TcpClient>>) {
    let is_connected = params.connect.value();
    let connect_color = if is_connected { egui::Color32::from_rgb(0, 180, 0) } else { egui::Color32::from_rgb(180, 0, 0) };
    let connect_label = if is_connected { "Connected" } else { "Disconnected" };
    if ui.add(egui::Button::new(egui::RichText::new(connect_label).color(egui::Color32::WHITE).size(14.0)).fill(connect_color).min_size(egui::vec2(200.0, 32.0))).clicked() {
        setter.begin_set_parameter(&params.connect);
        setter.set_parameter(&params.connect, !is_connected);
        setter.end_set_parameter(&params.connect);
    }

    ui.separator();

    ui.columns(2, |cols| {
        cols[0].label("Scene A (CC55)");
        cols[0].add(widgets::ParamSlider::for_param(&params.scene_a, setter));
        cols[0].label("Scene B (CC56)");
        cols[0].add(widgets::ParamSlider::for_param(&params.scene_b, setter));
        cols[0].label("Scene Morph (Crossfader)");
        cols[0].add(widgets::ParamSlider::for_param(&params.scene_morph, setter));

        cols[1].label("Filter Sweep");
        cols[1].add(widgets::ParamSlider::for_param(&params.filter_sweep, setter));
        cols[1].label("Track Level");
        cols[1].add(widgets::ParamSlider::for_param(&params.track_level, setter));
        cols[1].label("Pattern");
        cols[1].add(widgets::ParamSlider::for_param(&params.pattern, setter));
        cols[1].horizontal(|ui| {
            let pattern_val = params.pattern.value();
            for (label, style) in [("Cut", "cut"), ("Fade", "fade_out"), ("Filter", "filter_down")] {
                if ui.button(label).clicked() {
                    if let Ok(mut tcp) = tcp.lock() {
                        tcp.send(serde_json::json!({"type":"macro","macro":"pattern_transition","pattern":pattern_val,"style":style}));
                    }
                }
            }
        });
        cols[1].label("Track Channel (MIDI Notes)");
        cols[1].add(widgets::ParamSlider::for_param(&params.track_channel, setter));
    });

    ui.separator();

    ui.horizontal_wrapped(|ui| {
        ui.label("Mutes");
        for i in 0..8usize {
            let param = params.ch_mute(i);
            let label = format!("T{}", i + 1);
            if mute_button(ui, &label, param.value()) {
                setter.begin_set_parameter(param);
                setter.set_parameter(param, !param.value());
                setter.end_set_parameter(param);
            }
        }
        ui.separator();
        if ui.button("Snapshot").clicked() {
            let name = format!("live_{}", chrono_like_timestamp());
            if let Ok(mut tcp) = tcp.lock() { tcp.send(serde_json::json!({"type":"macro","macro":"snapshot","name":name})); }
        }
    });
}

fn draw_all_track_sections(ui: &mut egui::Ui, setter: &ParamSetter, track: &TrackParams) {
    ui.columns(2, |cols| {
        for &sec in &[Section::Src, Section::Lfo, Section::Fx2] {
            cols[0].label(egui::RichText::new(sec.label()).strong().size(12.0));
            draw_track_section(&mut cols[0], setter, sec, track);
            cols[0].add_space(4.0);
        }
        for &sec in &[Section::Amp, Section::Fx1] {
            cols[1].label(egui::RichText::new(sec.label()).strong().size(12.0));
            draw_track_section(&mut cols[1], setter, sec, track);
            cols[1].add_space(4.0);
        }
    });
}

fn draw_track_section(ui: &mut egui::Ui, setter: &ParamSetter, section: Section, track: &TrackParams) {
    let ccs = section.ccs();
    let sec_params = track.section(section);
    for (i, &(label, cc)) in ccs.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("{label:>8} (CC{cc})"));
            ui.add(widgets::ParamSlider::for_param(sec_params.param_at(i), setter));
        });
    }
}

fn chrono_like_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    format!("{secs}")
}

impl ClapPlugin for LoomControl {
    const CLAP_ID: &'static str = "com.k5sano.loom-control";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Octatrack MKII control surface");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Utility, ClapFeature::Custom("midi-controller")];
}

impl Vst3Plugin for LoomControl {
    const VST3_CLASS_ID: [u8; 16] = *b"LoomCtrl_k5sano0";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Tools];
}

nih_export_clap!(LoomControl);
nih_export_vst3!(LoomControl);
