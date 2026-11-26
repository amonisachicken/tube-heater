mod frames;
mod spot2d;

use std::time::{Duration, Instant};

use iced::keyboard::{self, key::Named, Key};
use iced::mouse;
use iced::widget::{container, image, mouse_area, row, stack, Space};
use iced::{
    Alignment, Color, ContentFit, Element, Length, Padding, Point, Size, Subscription, Task, Theme,
};

const WINDOW_W: f32 = 1024.0;
const WINDOW_H: f32 = 640.0;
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

fn main() -> iced::Result {
    iced::application("TUBE HEATER", update, view)
        .window_size(Size::new(WINDOW_W, WINDOW_H))
        .resizable(false)
        .centered()
        .antialiasing(true)
        .theme(|_| Theme::Dark)
        .subscription(subscription)
        .run()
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
    nameplate_cursor: Option<Point>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    fn new() -> Self {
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

        let picker_open = std::env::args().any(|arg| arg == "--picker");

        Self {
            selected: 0,
            frame: 20,
            frame_accum: Duration::ZERO,
            last_tick: Instant::now(),
            picker_open,
            placeholder_open: false,
            hovered: Some(0),
            fade_from: 0,
            fade_to: 0,
            fade: 1.0,
            gain: 0.5,         // K1 index 50 = 50
            level: 0.5,        // K3 index 50 = pointer up / 50%
            bass: 0,           // FLAT
            voltage_300: true, // 300 V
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
            nameplate_cursor: None,
        }
    }

    fn k1_index(&self) -> usize {
        (self.gain * 100.0).round().clamp(0.0, 100.0) as usize
    }

    fn k3_index(&self) -> usize {
        (self.level * 100.0).round().clamp(0.0, 100.0) as usize
    }
}

fn subscription(_state: &App) -> Subscription<Message> {
    let ticks = iced::time::every(Duration::from_millis(16)).map(Message::Tick);
    let keys = keyboard::on_key_press(|key, _modifiers| {
        if matches!(key, Key::Named(Named::Escape)) {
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
                    state.spot_handle = image::Handle::from_rgba(
                        spot2d::WIDTH,
                        spot2d::HEIGHT,
                        spot2d::compose(nx, ny),
                    );
                }
                state.frame_accum = Duration::ZERO;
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
            state.spot_handle = image::Handle::from_rgba(
                spot2d::WIDTH,
                spot2d::HEIGHT,
                spot2d::compose(state.spot_pos.x, state.spot_pos.y),
            );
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
            state.drag = Some(Drag::Gain);
            state.drag_origin = None;
            state.drag_start = state.gain;
        }
        Message::LevelPress => {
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
                }
                Some(Drag::Level) => {
                    state.level = (state.drag_start - delta / 120.0).clamp(0.0, 1.0);
                }
                None => {}
            }
        }
        Message::DragRelease => {
            state.drag = None;
            state.drag_origin = None;
        }
        Message::BassSelect(index) => {
            if index < 10 {
                state.bass = index;
            }
        }
        Message::BassStepForward => {
            state.bass = (state.bass + 1) % 10;
        }
        Message::ToggleVoltage => {
            state.voltage_300 = !state.voltage_300;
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
    let toggle_hit = mouse_area(Space::new(
        Length::Fixed(TOGGLE_HIT.2),
        Length::Fixed(TOGGLE_HIT.3),
    ))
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
    let nameplate_hit = mouse_area(Space::new(
        Length::Fixed(NAMEPLATE_BOX.2),
        Length::Fixed(NAMEPLATE_BOX.3),
    ))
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
    let center_hit = mouse_area(Space::new(Length::Fixed(68.0), Length::Fixed(68.0)))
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
        let hit = mouse_area(Space::new(Length::Fixed(40.0), Length::Fixed(28.0)))
            .on_press(Message::BassSelect(index))
            .interaction(mouse::Interaction::Pointer);
        children.push(at(hit, 40.0, 28.0, position.0 - 20.0, position.1 - 14.0));
    }

    // Drag capture: full-window layer until release.
    if state.drag.is_some() {
        let drag_layer = mouse_area(
            container(Space::new(Length::Fill, Length::Fill))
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
        mouse_area(container(Space::new(Length::Fill, Length::Fill)))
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
mod tests {
    use super::*;

    fn tick(app: &mut App, millis: u64) {
        let now = app.last_tick + Duration::from_millis(millis);
        let _ = update(app, Message::Tick(now));
    }

    #[test]
    fn animation_advances_at_eight_fps() {
        let mut app = App::new();
        app.selected = 0;
        app.frame = 0;
        app.frame_accum = Duration::ZERO;
        app.last_tick = Instant::now();

        for _ in 0..8 {
            tick(&mut app, 16);
        }
        assert_eq!(app.frame, 1);

        for _ in 0..(8 * 40) {
            tick(&mut app, 16);
        }
        assert_eq!(app.frame, 1);
    }

    #[test]
    fn picker_fades_and_selects() {
        let mut app = App::new();
        let _ = update(&mut app, Message::OpenPicker);
        assert!(app.picker_open);

        let _ = update(&mut app, Message::HoverTube(2));
        assert_eq!(app.hovered, Some(2));
        assert_eq!(app.fade_to, 2);
        assert_eq!(app.fade, 0.0);

        for _ in 0..20 {
            tick(&mut app, 16);
        }
        assert!(app.fade >= 1.0);
        assert_eq!(app.fade_from, 2);

        let _ = update(&mut app, Message::SelectTube(2));
        assert_eq!(app.selected, 2);
        assert!(!app.picker_open);
        assert_eq!(app.frame, 20);
    }

    #[test]
    fn defaults_and_tiles() {
        let app = App::new();
        assert_eq!(app.k1_index(), 50);
        assert_eq!(app.k3_index(), 50);
        assert_eq!(app.bass, 0);
        assert!(app.voltage_300);
    }

    #[test]
    fn placeholder_opens_and_returns() {
        let mut app = App::new();
        let _ = update(&mut app, Message::OpenPlaceholder);
        assert!(app.placeholder_open);
        let _ = update(&mut app, Message::Back);
        assert!(!app.placeholder_open);
    }

    #[test]
    fn spot_moves_and_closes() {
        let mut app = App::new();
        let _ = update(&mut app, Message::OpenPlaceholder);
        assert!(app.placeholder_open);
        assert_eq!(
            app.spot_pos,
            Point::new(NAMEPLATE_CENTER.0, NAMEPLATE_CENTER.1)
        );
        let _ = update(&mut app, Message::SpotMove(900.0, 120.0));
        assert_eq!(app.spot_target, Point::new(900.0, 120.0));
        let before = app.spot_pos;
        for _ in 0..8 {
            tick(&mut app, 16);
        }
        assert!(app.spot_pos.x > before.x);
        let _ = update(&mut app, Message::ClosePlaceholder);
        assert!(!app.placeholder_open);
    }

    #[test]
    fn spot_starts_at_nameplate_click_point() {
        let mut app = App::new();
        let _ = update(&mut app, Message::NameplateHover(680.0, 500.0));
        let _ = update(&mut app, Message::OpenPlaceholder);
        assert_eq!(app.spot_pos, Point::new(680.0, 500.0));
        assert_eq!(app.spot_target, Point::new(680.0, 500.0));
    }

    #[test]
    fn controls_move() {
        let mut app = App::new();
        let _ = update(&mut app, Message::GainPress);
        let _ = update(&mut app, Message::DragMove(100.0));
        let _ = update(&mut app, Message::DragMove(80.0));
        assert!(app.gain > 0.5);
        let _ = update(&mut app, Message::DragRelease);

        let _ = update(&mut app, Message::LevelPress);
        let _ = update(&mut app, Message::DragMove(100.0));
        let _ = update(&mut app, Message::DragMove(90.0));
        assert!(app.level > 0.5);
        let _ = update(&mut app, Message::DragRelease);

        let _ = update(&mut app, Message::BassSelect(9));
        assert_eq!(app.bass, 9);
        let _ = update(&mut app, Message::BassStepForward);
        assert_eq!(app.bass, 0);
        let _ = update(&mut app, Message::ToggleVoltage);
        assert!(!app.voltage_300);
    }
}
