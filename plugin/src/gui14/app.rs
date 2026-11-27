use crate::gui_shared::{frames, spot2d};

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::generated::params::PluginParams;
use iced_baseview::keyboard::{key::Named, Key};
use iced_baseview::mouse;
use iced_baseview::widget::{container, image, mouse_area, row, stack, Space};
use iced_baseview::{
    Alignment, Color, ContentFit, Element, Length, Padding, Point, Subscription, Task, Theme,
};
use nih_plug::prelude::{GuiContext, ParamSetter};

pub const WINDOW_W: f32 = 1024.0;
pub const WINDOW_H: f32 = 640.0;
const PANEL_X: f32 = 360.0;

const FRAME_COUNT: usize = 40;
const FRAME_TIME: Duration = Duration::from_millis(125); // 8 fps / 5 s
const FADE_TIME: f32 = 0.22;

const TUBE_X: f32 = 0.0;
const TUBE_Y: f32 = 0.0;
const TUBE_W: f32 = 360.0;
const TUBE_H: f32 = 640.0;

// Tile boxes are the downstream 3D build's panel-local UI rectangles.
// redd17-04 interactive tile boxes (panel-local 1x).
// redd17-04 tiles warped into the single-homography region (panel-local 1x).
const K1_BOX: (f32, f32, f32, f32) = (218.5, 208.0, 225.5, 223.5);
const K3_BOX: (f32, f32, f32, f32) = (118.5, 112.0, 82.5, 82.0);
const K2_BOX: (f32, f32, f32, f32) = (395.5, 51.0, 233.5, 204.5);
const TOGGLE_BOX: (f32, f32, f32, f32) = (118.0, 367.5, 203.0, 226.0);
// Hit area ends symmetric to its left edge around the switch centre x=170:
// 118 + 2*(170-118) = 222.
const TOGGLE_HIT: (f32, f32, f32, f32) = (118.0, 367.5, 104.0, 226.0);

// Clickable nameplate block: "Tube Heater" through "STUDIO".
const NAMEPLATE_BOX: (f32, f32, f32, f32) = (250.0, 465.0, 190.0, 115.0);
const NAMEPLATE_CENTER: (f32, f32) = (
    PANEL_X + NAMEPLATE_BOX.0 + NAMEPLATE_BOX.2 / 2.0,
    NAMEPLATE_BOX.1 + NAMEPLATE_BOX.3 / 2.0,
);

// Warped K2 centre and label positions, full-canvas coordinates.
const K2_CENTER: (f32, f32) = (859.46, 154.54);
const K2_LABELS: [(f32, f32); 10] = [
    (824.80, 214.70),
    (797.37, 185.71),
    (790.39, 146.48),
    (806.13, 109.95),
    (839.39, 88.10),
    (879.23, 88.10),
    (912.59, 109.95),
    (928.49, 146.48),
    (921.69, 185.71),
    (894.39, 214.70),
];

/// Create the baseview/iced 0.14 editor window for this plugin instance.
///
/// This must be called on the host's GUI thread. On macOS baseview requires the
/// main thread to create the NSView; on Linux/Windows baseview runs its own
/// window thread. The window handle is kept by the caller and closes on drop.
pub fn create_window(
    params: Arc<PluginParams>,
    context: Arc<dyn GuiContext>,
    params_dirty: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
    parent: Option<iced_baseview::baseview::ParentWindowHandle>,
) -> Result<iced_baseview::baseview::Window, iced_baseview::baseview::Error> {
    let mut settings = iced_baseview::IcedWindowSettings::new()
        .with_title("TUBE HEATER")
        .with_size(iced_baseview::baseview::dpi::LogicalSize {
            width: WINDOW_W as f64,
            height: WINDOW_H as f64,
        })
        .with_resizable(false)
        .with_always_redraw(true);
    settings.parent = parent;

    let boot_params = params.clone();
    let boot_context = context.clone();
    let boot_dirty = params_dirty.clone();
    let boot_shutdown = shutdown.clone();
    let boot = move || {
        let app = App::new(
            boot_params.clone(),
            boot_context.clone(),
            boot_dirty.clone(),
            boot_shutdown.clone(),
        );
        let task = app.preload_task();
        (app, task)
    };

    let notifier = iced_baseview::PollSubNotifier::new();
    let (window, _sender) = iced_baseview::create_window(
        settings,
        notifier,
        move |_shared| {
            Ok(iced_baseview::application(boot, update, view)
                .title(gui_title)
                .subscription(subscription)
                .theme(gui_theme)
                .antialiasing(true)
                .run())
        },
        None,
    )?;

    Ok(window)
}

fn gui_title(_state: &App) -> String {
    "TUBE HEATER".to_string()
}

fn gui_theme(_state: &App) -> Theme {
    Theme::Dark
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drag {
    Gain,
    Level,
}

#[derive(Debug, Clone)]
enum Message {
    Tick(Instant),
    OpenPicker,
    Back,
    OpenPlaceholder,
    ClosePlaceholder,
    SpotMove(f32, f32),
    SpotReady(image::Handle),
    NameplateHover(f32, f32),
    HoverTube(usize),
    SelectTube(usize),
    GainPress,
    LevelPress,
    DragMove(f32),
    DragRelease,
    BassSelect(usize),
    BassStepForward,
    ToggleVoltage,
}

struct App {
    selected: usize,
    frame: usize,
    frame_accum: Duration,
    last_tick: Instant,
    picker_open: bool,
    placeholder_open: bool,
    hovered: Option<usize>,
    fade_from: usize,
    fade_to: usize,
    fade: f32,
    gain: f32,
    level: f32,
    bass: usize,
    voltage_300: bool,
    drag: Option<Drag>,
    drag_origin: Option<f32>,
    drag_start: f32,
    background: image::Handle,
    spot_handles: Vec<image::Handle>,
    frame_handles: Vec<Vec<image::Handle>>,
    k1_handles: Vec<image::Handle>,
    k3_handles: Vec<image::Handle>,
    k2_handles: Vec<image::Handle>,
    toggle_handles: Vec<image::Handle>,
    spot_handle: image::Handle,
    spot_pos: Point,
    spot_target: Point,
    /// The handle currently on screen and the position it was rendered for.
    spot_loaded_pos: Point,
    spot_request_pos: Point,
    spot_loading: bool,
    spot_allocation: Arc<Mutex<Option<image::Allocation>>>,
    /// Strong references to every preloaded atlas allocation. iced_wgpu trims
    /// images that are not referenced, which otherwise reloads the frame/tile
    /// textures asynchronously and causes black frames and stale buttons.
    preloaded: Arc<Mutex<Vec<image::Allocation>>>,
    nameplate_cursor: Option<Point>,

    // ---- DSP bridge -----------------------------------------------------
    params: Arc<PluginParams>,
    context: Arc<dyn GuiContext>,
    /// Set by `Editor::param_*_changed` when the host changes a value.
    params_dirty: Arc<AtomicBool>,
    /// Set by the editor guard when the host closes the window.
    shutdown: Arc<AtomicBool>,
}

impl App {
    fn new(
        params: Arc<PluginParams>,
        context: Arc<dyn GuiContext>,
        params_dirty: Arc<AtomicBool>,
        shutdown: Arc<AtomicBool>,
    ) -> Self {
        let background = image::Handle::from_bytes(frames::BACKGROUND);
        let spot_handles = frames::SPOTS
            .iter()
            .map(|bytes| image::Handle::from_bytes(*bytes))
            .collect();
        let frame_handles = frames::FRAMES
            .iter()
            .map(|model| {
                model
                    .iter()
                    .map(|bytes| image::Handle::from_bytes(*bytes))
                    .collect()
            })
            .collect();
        let k1_handles = frames::K1_TILES
            .iter()
            .map(|bytes| image::Handle::from_bytes(*bytes))
            .collect();
        let k3_handles = frames::K3_TILES
            .iter()
            .map(|bytes| image::Handle::from_bytes(*bytes))
            .collect();
        let k2_handles = frames::K2_TILES
            .iter()
            .map(|bytes| image::Handle::from_bytes(*bytes))
            .collect();
        let toggle_handles = frames::TOGGLE_TILES
            .iter()
            .map(|bytes| image::Handle::from_bytes(*bytes))
            .collect();
        let spot_pos = Point::new(NAMEPLATE_CENTER.0, NAMEPLATE_CENTER.1);
        let spot_handle = image::Handle::from_rgba(
            spot2d::WIDTH,
            spot2d::HEIGHT,
            spot2d::compose(spot_pos.x, spot_pos.y),
        );

        // 初始值直接取宿主参数（加载工程/预设时 GUI 立刻正确）。
        let selected = params.tube_model.value().round().clamp(0.0, 3.0) as usize;
        let gain = params.gain.value().clamp(0.0, 1.0);
        let level = params.level.value().clamp(0.0, 1.0);
        let bass = params.hi_pass.value().round().clamp(0.0, 9.0) as usize;
        let voltage_300 = params.voltage_300.value();

        Self {
            selected,
            frame: 20,
            frame_accum: Duration::ZERO,
            last_tick: Instant::now(),
            picker_open: false,
            placeholder_open: false,
            hovered: Some(selected),
            fade_from: selected,
            fade_to: selected,
            fade: 1.0,
            gain,
            level,
            bass,
            voltage_300,
            drag: None,
            drag_origin: None,
            drag_start: 0.0,
            background,
            spot_handles,
            frame_handles,
            k1_handles,
            k3_handles,
            k2_handles,
            toggle_handles,
            spot_handle,
            spot_pos,
            spot_target: spot_pos,
            spot_loaded_pos: spot_pos,
            spot_request_pos: spot_pos,
            spot_loading: false,
            spot_allocation: Arc::new(Mutex::new(None)),
            preloaded: Arc::new(Mutex::new(Vec::new())),
            nameplate_cursor: None,

            params,
            context,
            params_dirty,
            shutdown,
        }
    }

    fn k1_index(&self) -> usize {
        (self.gain * 100.0).round().clamp(0.0, 100.0) as usize
    }

    fn k3_index(&self) -> usize {
        (self.level * 100.0).round().clamp(0.0, 100.0) as usize
    }

    /// Load every static atlas image once and hold the allocations. Without
    /// this, iced_wgpu's image cache trims textures that are not hit in the
    /// current frame and reloads them asynchronously on the next animation
    /// frame, producing the black flashes and stale knobs seen in the DAW.
    fn preload_task(&self) -> Task<Message> {
        let mut handles = Vec::new();
        handles.push(self.background.clone());
        handles.extend(self.spot_handles.iter().cloned());
        handles.extend(self.frame_handles.iter().flatten().cloned());
        handles.extend(self.k1_handles.iter().cloned());
        handles.extend(self.k3_handles.iter().cloned());
        handles.extend(self.k2_handles.iter().cloned());
        handles.extend(self.toggle_handles.iter().cloned());
        handles.push(self.spot_handle.clone());

        let preloaded = self.preloaded.clone();
        Task::batch(handles.into_iter().map(move |handle| {
            let preloaded = preloaded.clone();
            image::allocate(handle).map(move |result| {
                if let Ok(allocation) = result {
                    preloaded.lock().unwrap().push(allocation);
                }
                Message::Tick(Instant::now())
            })
        }))
    }

    /// The host changed a parameter (or loaded a preset): pull the new values in.
    fn sync_from_host(&mut self) {
        let gain = self.params.gain.value().clamp(0.0, 1.0);
        if self.drag != Some(Drag::Gain) && (self.gain - gain).abs() > 1e-4 {
            self.gain = gain;
        }

        let level = self.params.level.value().clamp(0.0, 1.0);
        if self.drag != Some(Drag::Level) && (self.level - level).abs() > 1e-4 {
            self.level = level;
        }

        let bass = self.params.hi_pass.value().round().clamp(0.0, 9.0) as usize;
        if self.bass != bass {
            self.bass = bass;
        }

        let voltage_300 = self.params.voltage_300.value();
        if self.voltage_300 != voltage_300 {
            self.voltage_300 = voltage_300;
        }

        let tube = self.params.tube_model.value().round().clamp(0.0, 3.0) as usize;
        if self.selected != tube {
            self.selected = tube;
            self.hovered = Some(tube);
            self.fade_from = tube;
            self.fade_to = tube;
            self.fade = 1.0;
            self.frame = 20;
            self.frame_accum = Duration::ZERO;
        }
    }

    fn begin_gain(&self) {
        ParamSetter::new(self.context.as_ref()).begin_set_parameter(&self.params.gain);
    }

    fn end_gain(&self) {
        ParamSetter::new(self.context.as_ref()).end_set_parameter(&self.params.gain);
    }

    fn begin_level(&self) {
        ParamSetter::new(self.context.as_ref()).begin_set_parameter(&self.params.level);
    }

    fn end_level(&self) {
        ParamSetter::new(self.context.as_ref()).end_set_parameter(&self.params.level);
    }

    fn apply_gain(&self, value: f32) {
        ParamSetter::new(self.context.as_ref()).set_parameter(&self.params.gain, value);
    }

    fn apply_level(&self, value: f32) {
        ParamSetter::new(self.context.as_ref()).set_parameter(&self.params.level, value);
    }

    fn apply_hi_pass(&self, index: usize) {
        let setter = ParamSetter::new(self.context.as_ref());
        setter.begin_set_parameter(&self.params.hi_pass);
        setter.set_parameter(&self.params.hi_pass, index as f32);
        setter.end_set_parameter(&self.params.hi_pass);
    }

    fn apply_voltage(&self, on: bool) {
        let setter = ParamSetter::new(self.context.as_ref());
        setter.begin_set_parameter(&self.params.voltage_300);
        setter.set_parameter(&self.params.voltage_300, on);
        setter.end_set_parameter(&self.params.voltage_300);
    }

    fn apply_tube(&self, index: usize) {
        let setter = ParamSetter::new(self.context.as_ref());
        setter.begin_set_parameter(&self.params.tube_model);
        setter.set_parameter(&self.params.tube_model, index as f32);
        setter.end_set_parameter(&self.params.tube_model);
    }
}

fn subscription(_state: &App) -> Subscription<Message> {
    // A real 60 Hz timer. `poll_events` is event-driven (host parameter
    // notifications), not a clock; using it here froze knob rotation and the
    // spotlight animation whenever no input arrived.
    let ticks =
        iced_futures::backend::default::time::every(Duration::from_millis(16)).map(Message::Tick);
    let keys = iced_baseview::event::listen_with(|event, _status, _window| {
        if let iced_baseview::Event::Keyboard(iced_baseview::keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) = event
        {
            Some(Message::Back)
        } else {
            None
        }
    });

    Subscription::batch([ticks, keys])
}

fn update(state: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Tick(now) => {
            if state.shutdown.load(Ordering::Relaxed) {
                return iced_baseview::exit();
            }
            if state.params_dirty.swap(false, Ordering::Relaxed) {
                state.sync_from_host();
            }

            let dt = now
                .saturating_duration_since(state.last_tick)
                .min(Duration::from_millis(100));
            state.last_tick = now;

            if state.placeholder_open {
                let dtf = dt.as_secs_f32();
                let k = 1.0 - (-dtf / 0.055).exp();
                let nx = state.spot_pos.x + (state.spot_target.x - state.spot_pos.x) * k;
                let ny = state.spot_pos.y + (state.spot_target.y - state.spot_pos.y) * k;
                if (nx - state.spot_pos.x).abs() > 0.05 || (ny - state.spot_pos.y).abs() > 0.05 {
                    state.spot_pos = Point::new(nx, ny);
                }
                state.frame_accum = Duration::ZERO;

                // Generate the spotlight off the render path and only swap the
                // visible handle when its texture is resident. The old spot
                // stays visible instead of the whole view going black.
                if !state.spot_loading
                    && ((state.spot_pos.x - state.spot_loaded_pos.x).abs() > 0.5
                        || (state.spot_pos.y - state.spot_loaded_pos.y).abs() > 0.5)
                {
                    let request = state.spot_pos;
                    let handle = image::Handle::from_rgba(
                        spot2d::WIDTH,
                        spot2d::HEIGHT,
                        spot2d::compose(request.x, request.y),
                    );
                    state.spot_request_pos = request;
                    state.spot_loading = true;
                    let slot = state.spot_allocation.clone();
                    let cb_handle = handle.clone();
                    return image::allocate(handle).map(move |result| {
                        if let Ok(allocation) = result {
                            *slot.lock().unwrap() = Some(allocation);
                        }
                        Message::SpotReady(cb_handle.clone())
                    });
                }
            } else if state.picker_open {
                if state.fade < 1.0 {
                    state.fade = (state.fade + dt.as_secs_f32() / FADE_TIME).min(1.0);
                    if state.fade >= 1.0 {
                        state.fade_from = state.fade_to;
                    }
                }
                state.frame_accum = Duration::ZERO;
            } else {
                state.frame_accum += dt;
                while state.frame_accum >= FRAME_TIME {
                    state.frame_accum -= FRAME_TIME;
                    state.frame = (state.frame + 1) % FRAME_COUNT;
                }
            }
        }
        Message::OpenPicker => {
            state.picker_open = true;
            state.hovered = Some(state.selected);
            state.fade_from = state.selected;
            state.fade_to = state.selected;
            state.fade = 1.0;
            state.frame_accum = Duration::ZERO;
        }
        Message::Back => {
            if state.placeholder_open {
                state.placeholder_open = false;
            } else if state.picker_open {
                state.picker_open = false;
                state.frame_accum = Duration::ZERO;
            }
        }
        Message::OpenPlaceholder => {
            state.placeholder_open = true;
            state.spot_pos = state
                .nameplate_cursor
                .unwrap_or_else(|| Point::new(NAMEPLATE_CENTER.0, NAMEPLATE_CENTER.1));
            state.spot_target = state.spot_pos;
            // Keep the preloaded center spot visible until the click-position
            // texture has been allocated by the requested `image::allocate`.
            state.spot_loaded_pos = Point::new(NAMEPLATE_CENTER.0, NAMEPLATE_CENTER.1);
            state.spot_loading = false;
            state.frame_accum = Duration::ZERO;
        }
        Message::ClosePlaceholder => {
            state.placeholder_open = false;
        }
        Message::SpotMove(x, y) => {
            if state.placeholder_open {
                state.spot_target = Point::new(x.clamp(0.0, WINDOW_W), y.clamp(0.0, WINDOW_H));
            }
        }
        Message::SpotReady(handle) => {
            state.spot_handle = handle;
            state.spot_loaded_pos = state.spot_request_pos;
            state.spot_loading = false;
        }
        Message::NameplateHover(x, y) => {
            state.nameplate_cursor = Some(Point::new(x, y));
        }
        Message::HoverTube(index) => {
            if !state.picker_open || index >= frames::LABELS.len() {
                return Task::none();
            }
            if state.hovered != Some(index) {
                let dominant = if state.fade >= 0.5 {
                    state.fade_to
                } else {
                    state.fade_from
                };
                state.fade_from = dominant;
                state.fade_to = index;
                state.fade = 0.0;
                state.hovered = Some(index);
            }
        }
        Message::SelectTube(index) => {
            if index < frames::LABELS.len() {
                state.apply_tube(index);
                state.selected = index;
                state.picker_open = false;
                state.frame = 20;
                state.frame_accum = Duration::ZERO;
                state.fade_from = index;
                state.fade_to = index;
                state.fade = 1.0;
                state.hovered = Some(index);
            }
        }
        Message::GainPress => {
            state.begin_gain();
            state.drag = Some(Drag::Gain);
            state.drag_origin = None;
            state.drag_start = state.gain;
        }
        Message::LevelPress => {
            state.begin_level();
            state.drag = Some(Drag::Level);
            state.drag_origin = None;
            state.drag_start = state.level;
        }
        Message::DragMove(y) => {
            if state.drag_origin.is_none() {
                state.drag_origin = Some(y);
            }
            let delta = y - state.drag_origin.unwrap_or(y);
            match state.drag {
                Some(Drag::Gain) => {
                    state.gain = (state.drag_start - delta / 240.0).clamp(0.0, 1.0);
                    let gain = state.gain;
                    state.apply_gain(gain);
                }
                Some(Drag::Level) => {
                    state.level = (state.drag_start - delta / 120.0).clamp(0.0, 1.0);
                    let level = state.level;
                    state.apply_level(level);
                }
                None => {}
            }
        }
        Message::DragRelease => {
            match state.drag {
                Some(Drag::Gain) => state.end_gain(),
                Some(Drag::Level) => state.end_level(),
                None => {}
            }
            state.drag = None;
            state.drag_origin = None;
        }
        Message::BassSelect(index) => {
            if index < 10 {
                state.bass = index;
                state.apply_hi_pass(index);
            }
        }
        Message::BassStepForward => {
            state.bass = (state.bass + 1) % 10;
            let bass = state.bass;
            state.apply_hi_pass(bass);
        }
        Message::ToggleVoltage => {
            state.voltage_300 = !state.voltage_300;
            let on = state.voltage_300;
            state.apply_voltage(on);
        }
    }

    Task::none()
}

fn view(state: &App) -> Element<'_, Message> {
    if state.placeholder_open {
        spot_view(state)
    } else if state.picker_open {
        picker_view(state)
    } else {
        main_view(state)
    }
}

fn spot_view(state: &App) -> Element<'_, Message> {
    let screen = mouse_area(
        image(state.spot_handle.clone())
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Fill),
    )
    .on_move(|point| Message::SpotMove(point.x, point.y))
    .on_press(Message::ClosePlaceholder)
    .interaction(mouse::Interaction::Pointer);

    container(screen)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(Color::from_rgb(0.01, 0.012, 0.011).into()),
            ..container::Style::default()
        })
        .into()
}

fn at<'a>(
    content: impl Into<Element<'a, Message>>,
    width: f32,
    height: f32,
    x: f32,
    y: f32,
) -> Element<'a, Message> {
    container(
        container(content)
            .width(Length::Fixed(width))
            .height(Length::Fixed(height)),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        top: y,
        right: 0.0,
        bottom: 0.0,
        left: x,
    })
    .align_x(Alignment::Start)
    .align_y(Alignment::Start)
    .into()
}

fn bass_label_position(index: usize) -> (f32, f32) {
    K2_LABELS[index]
}

fn main_view(state: &App) -> Element<'_, Message> {
    let background = image(state.background.clone())
        .width(Length::Fill)
        .height(Length::Fill)
        .content_fit(ContentFit::Fill);

    let frame = image(state.frame_handles[state.selected][state.frame].clone())
        .width(Length::Fixed(TUBE_W))
        .height(Length::Fixed(TUBE_H))
        .content_fit(ContentFit::Cover);

    let tube = mouse_area(frame)
        .on_press(Message::OpenPicker)
        .interaction(mouse::Interaction::Pointer);

    let tube_layer = container(tube)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: TUBE_Y,
            right: 0.0,
            bottom: 0.0,
            left: TUBE_X,
        })
        .align_x(Alignment::Start)
        .align_y(Alignment::Start);

    // K3 LEVEL: body + cast shadow tile, 101 states.
    let k3 = image(state.k3_handles[state.k3_index()].clone())
        .width(Length::Fixed(K3_BOX.2))
        .height(Length::Fixed(K3_BOX.3));
    let k3 = mouse_area(k3)
        .on_press(Message::LevelPress)
        .interaction(mouse::Interaction::Pointer);

    // K2 HI-PASS: tile includes labels; labels/centre are separate hit areas.
    let k2 = image(state.k2_handles[state.bass].clone())
        .width(Length::Fixed(K2_BOX.2))
        .height(Length::Fixed(K2_BOX.3));

    // P08 toggle: tile includes the labels and its shadow.
    let toggle = image(state.toggle_handles[if state.voltage_300 { 0 } else { 1 }].clone())
        .width(Length::Fixed(TOGGLE_BOX.2))
        .height(Length::Fixed(TOGGLE_BOX.3));
    let toggle_hit = mouse_area(
        Space::new()
            .width(Length::Fixed(TOGGLE_HIT.2))
            .height(Length::Fixed(TOGGLE_HIT.3)),
    )
    .on_press(Message::ToggleVoltage)
    .interaction(mouse::Interaction::Pointer);

    // K1 GAIN: body + scale tile, 101 states; pasted last for the overlap rules.
    let k1 = image(state.k1_handles[state.k1_index()].clone())
        .width(Length::Fixed(K1_BOX.2))
        .height(Length::Fixed(K1_BOX.3));
    let k1 = mouse_area(k1)
        .on_press(Message::GainPress)
        .interaction(mouse::Interaction::Pointer);

    let mut children = vec![
        background.into(),
        tube_layer.into(),
        at(k2, K2_BOX.2, K2_BOX.3, PANEL_X + K2_BOX.0, K2_BOX.1),
        at(
            toggle,
            TOGGLE_BOX.2,
            TOGGLE_BOX.3,
            PANEL_X + TOGGLE_BOX.0,
            TOGGLE_BOX.1,
        ),
        at(
            toggle_hit,
            TOGGLE_HIT.2,
            TOGGLE_HIT.3,
            PANEL_X + TOGGLE_HIT.0,
            TOGGLE_HIT.1,
        ),
        at(k3, K3_BOX.2, K3_BOX.3, PANEL_X + K3_BOX.0, K3_BOX.1),
        at(k1, K1_BOX.2, K1_BOX.3, PANEL_X + K1_BOX.0, K1_BOX.1),
    ];

    // nameplate click area (Tube Heater ... STUDIO)
    let nameplate_hit = mouse_area(
        Space::new()
            .width(Length::Fixed(NAMEPLATE_BOX.2))
            .height(Length::Fixed(NAMEPLATE_BOX.3)),
    )
    .on_move(|point| {
        Message::NameplateHover(
            PANEL_X + NAMEPLATE_BOX.0 + point.x,
            NAMEPLATE_BOX.1 + point.y,
        )
    })
    .on_press(Message::OpenPlaceholder)
    .interaction(mouse::Interaction::Pointer);
    children.push(at(
        nameplate_hit,
        NAMEPLATE_BOX.2,
        NAMEPLATE_BOX.3,
        PANEL_X + NAMEPLATE_BOX.0,
        NAMEPLATE_BOX.1,
    ));

    // central circular HI-PASS area
    let center_hit = mouse_area(
        Space::new()
            .width(Length::Fixed(68.0))
            .height(Length::Fixed(68.0)),
    )
    .on_press(Message::BassStepForward)
    .interaction(mouse::Interaction::Pointer);
    children.push(at(
        center_hit,
        68.0,
        68.0,
        K2_CENTER.0 - 34.0,
        K2_CENTER.1 - 34.0,
    ));

    // enlarged HI-PASS label hit areas
    for index in 0..10 {
        let position = bass_label_position(index);
        let hit = mouse_area(
            Space::new()
                .width(Length::Fixed(40.0))
                .height(Length::Fixed(28.0)),
        )
        .on_press(Message::BassSelect(index))
        .interaction(mouse::Interaction::Pointer);
        children.push(at(hit, 40.0, 28.0, position.0 - 20.0, position.1 - 14.0));
    }

    // Drag capture: full-window layer until release.
    if state.drag.is_some() {
        let drag_layer = mouse_area(
            container(Space::new().width(Length::Fill).height(Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_move(|point| Message::DragMove(point.y))
        .on_release(Message::DragRelease)
        .interaction(mouse::Interaction::Pointer);

        children.push(
            container(drag_layer)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        );
    }

    container(stack(children))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(Color::from_rgb(0.02, 0.03, 0.03).into()),
            ..container::Style::default()
        })
        .into()
}

fn picker_view(state: &App) -> Element<'_, Message> {
    let base = image(state.spot_handles[state.fade_from].clone())
        .width(Length::Fill)
        .height(Length::Fill)
        .content_fit(ContentFit::Cover);

    let overlay = image(state.spot_handles[state.fade_to].clone())
        .width(Length::Fill)
        .height(Length::Fill)
        .content_fit(ContentFit::Cover)
        .opacity(state.fade);

    let zones = row((0..frames::LABELS.len()).map(|index| {
        mouse_area(container(
            Space::new().width(Length::Fill).height(Length::Fill),
        ))
        .on_enter(Message::HoverTube(index))
        .on_press(Message::SelectTube(index))
        .interaction(mouse::Interaction::Pointer)
        .into()
    }))
    .width(Length::Fill)
    .height(Length::Fill);

    container(stack(vec![
        base.into(),
        overlay.into(),
        container(zones)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    ]))
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Color::from_rgb(0.01, 0.02, 0.02).into()),
        ..container::Style::default()
    })
    .into()
}

#[cfg(test)]
mod bridge_tests {
    use super::*;
    use nih_plug::prelude::{ParamPtr, PluginApi, PluginState};
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingContext {
        values: Mutex<Vec<f32>>,
    }

    impl GuiContext for RecordingContext {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Standalone
        }
        fn request_resize(&self) -> bool {
            false
        }
        unsafe fn raw_begin_set_parameter(&self, _param: ParamPtr) {}
        unsafe fn raw_set_parameter_normalized(&self, _param: ParamPtr, normalized: f32) {
            self.values.lock().unwrap().push(normalized);
        }
        unsafe fn raw_end_set_parameter(&self, _param: ParamPtr) {}
        fn get_state(&self) -> PluginState {
            unimplemented!()
        }
        fn set_state(&self, _state: PluginState) {
            unimplemented!()
        }
    }

    #[test]
    fn controls_write_host_parameters() {
        let params = Arc::new(PluginParams::default());
        let context = Arc::new(RecordingContext::default());
        let mut app = App::new(
            params,
            context.clone(),
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );

        let _ = update(&mut app, Message::BassSelect(9));
        assert_eq!(app.bass, 9);

        let _ = update(&mut app, Message::ToggleVoltage);
        assert!(!app.voltage_300);

        let _ = update(&mut app, Message::SelectTube(3));
        assert_eq!(app.selected, 3);

        let _ = update(&mut app, Message::GainPress);
        let _ = update(&mut app, Message::DragMove(80.0));
        let _ = update(&mut app, Message::DragMove(60.0));
        let _ = update(&mut app, Message::DragRelease);
        assert!(app.gain > 0.5);

        let values = context.values.lock().unwrap();
        assert!(!values.is_empty(), "GUI 没有调用 ParamSetter");
        assert!(
            values.iter().any(|v| (*v - 1.0).abs() < 1e-4),
            "没有 hi_pass/tube=9/3 的归一化值"
        );
        assert!(values.iter().any(|v| *v == 0.0), "没有 120V 的布尔值");
    }
}
