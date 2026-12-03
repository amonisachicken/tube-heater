# Tube Heater iced GUI integration

Source GUI: <https://github.com/amonisachicken/tube-heater> (commit `d0aa404`).
Assets live in `gui/app/assets/`（与独立 GUI 共用） and are shared by all platforms.

| Platform | GUI stack | Parent embedding |
|---|---|---|
| Linux | iced 0.14 + iced_baseview 0.6.0 + baseview 0.4.2 (patched) | X11 child |
| macOS | iced 0.14 + iced_baseview 0.6.0 + baseview 0.4.2 (patched) | `NSView` child on the host main thread |
| Windows | iced 0.14 + iced_baseview 0.6.0 + baseview 0.4.2 | Win32 child (host message loop) |

## What lives where

| Path | Content |
|---|---|
| `plugin/src/gui_shared/frames.rs`, `spot2d.rs`（引用 `gui/app/assets`） | unchanged GUI asset tables / spotlight compositor, shared by both backends |
| `gui/app/assets/`（与独立 GUI 共用） | the GUI repo's `gui/app/assets` (embedded with `include_bytes!`) |
| `plugin/src/gui14/app.rs` | iced 0.14 app, reads/writes the five nih-plug params |
| `plugin/src/editor.rs` | iced 0.14 / baseview nih-plug editor (X11 / NSView / Win32 HWND) |
| `vendor/baseview/` | baseview 0.4.2 with the macOS NSTimer fallback (see below) |

`plugin/Cargo.toml` uses `iced_baseview` + `raw-window-handle` on Linux,
macOS and Windows (Linux additionally enables the X11 backend). `Cargo.toml`
patches `baseview` to `vendor/baseview`. The generated `plugin_impl.rs` calls
`crate::editor::make(...)` unchanged.

## Parameter bridge

The GUI's five controls map 1:1 to the nih-plug params:

| GUI state | Param | Setter |
|---|---|---|
| `gain` | `gain` (Float 0..1) | drag begin/set/end via `ParamSetter` |
| `level` | `level` (Float 0..1) | drag begin/set/end via `ParamSetter` |
| `bass` | `hi_pass` (Float 0..9) | begin/set/end per detent |
| `voltage_300` | `voltage_300` (Bool) | begin/set/end per toggle |
| `selected` | `tube_model` (Float 0..3) | begin/set/end per picker click |

Host → GUI: `Editor::param_value_changed` / `param_values_changed` set an
`AtomicBool`; the 60 Hz iced tick pulls `Param::value()` into the GUI state
(skipping the control currently being dragged).

## 60 Hz timer (important)

Earlier iced 0.14 port used `iced_baseview::poll_events()` as the tick. That
subscription is **event-driven** (host parameter notifications), not a clock.
The GUI therefore stopped animating when no input arrived; the nameplate
spotlight stayed at its initial position. The final version uses a real timer:

```rust
iced_futures::backend::default::time::every(Duration::from_millis(16))
    .map(Message::Tick)
```

`iced_baseview` is built with `tokio` + `thread-pool` (the latter also enables
`futures/executor`), and `iced_futures` is a direct dependency with `tokio`.
This is the same 60 Hz/16 ms cadence as the original GUI code.

## Image atlas and async allocations (the ghosting/black-frame root cause)

iced_wgpu 0.14 uses a **2048×2048 image atlas** and trims entries that are not
referenced by the current frame. Image uploads are asynchronous. This GUI has
roughly 200 long-lived tile textures (40 tube frames × 4 tubes, 101 K1 states,
101 K3 states, K2/toggle/background/spot tiles), plus a spotlight image that
used to be regenerated every 60 Hz tick.

Without pinning those allocations, the renderer evicted a frame/tile after it
was no longer the current one, then asynchronously reloaded it on the next
animation step. The visible result was exactly the reported behavior:

- old knob tiles left on the fixed background (stale texture + partial redraw);
- black frames until a reloaded tube frame appeared (tube flicker);
- the placeholder view black except for the old spotlight until the new 1 MB
  spot texture finished uploading.

The fix is in `gui14/app.rs`:

- `App::preload_task()` calls `image::allocate()` for every static handle at
  boot and keeps the returned `image::Allocation`s in `App::preloaded`, so
  iced_wgpu's cache never trims them.
- The moving spotlight is allocated off the render path. `SpotReady` swaps the
  visible handle only after the new texture is resident; the old spot remains
  visible in the meantime instead of the view going black.

This costs roughly 180–200 MB of GPU/atlas memory, but removes the per-frame
upload/eviction churn entirely.

## baseview window model (Linux / macOS / Windows)

1. `Editor::spawn` is called by the host on its GUI thread. On macOS this is the
   main thread; baseview requires it for `NSView` creation. On Windows the
   baseview child HWND is created lazily by `window.show()` on the host GUI
   thread and the DAW's message loop dispatches its messages.
2. `editor::spawn` converts nih-plug's `ParentWindowHandle` (`X11Window`,
   `AppKitNsView`, `Win32Hwnd`) to a `baseview::ParentWindowHandle` through a
   `HasWindowHandle` wrapper (`raw-window-handle 0.6`).
3. `gui14::create_window` builds an `IcedWindowSettings` with that parent and
   calls `iced_baseview::create_window`; the iced program uses the same
   `App`/`update`/`view`/`subscription` functions as the iced 0.13 app.
4. `window.show()` attaches the iced view to the host's X11 window / NSView.
   The returned `IcedBaseviewGuard` owns the baseview `Window`; dropping it
   closes the child view.
5. No iced thread and no `run_until_closed`: baseview owns the event loop (its
   own window thread on X11, the host's `NSApplication` run loop on macOS, and
   the host's Win32 message loop on Windows). The iced 60 Hz timer drives
   animation and host-parameter sync.

### Why `vendor/baseview`

iced_baseview 0.6 uses baseview 0.4.2, which calls
`-[NSView displayLinkWithTarget:selector:]`. That API is unavailable on macOS
12.7.6, where it panics with `method not found` at editor creation. iced_baseview
0.5.2 / baseview 0.3.7 avoids that call, but its renderer produced knob ghosting
and a frozen spotlight.

`vendor/baseview` is baseview 0.4.2 with the macOS frame loop replaced by a
60 Hz `NSTimer` (the `frame_timer`/`frame_view` fields in
`platform/macos/view.rs`). `set_next_frame_needed(true)` schedules the timer;
`false`/close invalidates it. This works on macOS 12 and keeps iced_baseview
0.6's clean redraw path. Linux uses the same baseview source but the patched
code is macOS-only.

### iced 0.14 port details

- `Space::new(Length, Length)` → `Space::new().width(...).height(...)`;
- `keyboard::on_key_press` → `iced_baseview::event::listen_with`;
- `iced::time::every` → `iced_futures::backend::default::time::every`;
- `iced::application(...)` boot → `iced_baseview::application(boot, update, view)`
  with a `Fn` boot closure (Arc clones, not moves);
- `TitleFn`/`ThemeFn` use named functions rather than inferred closures.

## Verification performed

### Linux (installed, iced 0.14 / baseview 0.4.2)

- Minimal CLAP host with a real X11 parent (`--gui --parent <id>`):
  `children=1`, child `1024×640`, `map=2`; parent capture is
  [`gui-embedded-linux14.png`](gui-embedded-linux14.png).
- Spotlight tracking measured on the placeholder view: pointer delta
  `(+400,+200)` gives spotlight centroid delta `(+400.9,+198.9)`.
- After the preload/SpotReady fix, direct synthetic X11 events (bypassing the
  window-manager coordinate ambiguity) were used to click the nameplate, move
  the spotlight, close it, and drag LEVEL. Captured frames have no black frames
  (minimum mean luminance 36/255, not 0) and the knob sequence has no stale
  tiles.
- The tube animation frames stay fully rendered; the per-frame texture churn is
  gone.
- `cargo test -p tube-heater --lib` still passes (DSP/params unaffected).

The installed Linux copies are:

```text
~/.clap/Tube Heater Mono.clap
~/.clap/Tube Heater Stereo.clap
~/.vst3/Tube Heater Mono.vst3
~/.vst3/Tube Heater Stereo.vst3
```

The previous iced 0.13 copies are backed up under `/tmp/linux-iced13-backup/`.

### Windows (x86_64 MSVC, iced 0.14 / baseview 0.4.2)

- `cargo check --target x86_64-pc-windows-msvc` passes on the Windows
  BuildTools/MSVC container.
- Release `cargo nih-plug bundle` builds and installs Mono/Stereo:
  `C:\Program Files\Common Files\VST3\` and
  `C:\Program Files\Common Files\CLAP\`.
- `clap_entry` / `GetPluginFactory` exports and PE `x86_64` verified.
- A minimal Win32 CLAP host in the container reaches `gui.create` and
  `set_parent` and selects the D3D12 **Basic Render Driver**, but the container
  has no interactive display/GPU; wgpu's swapchain creation fails with
  `Surface::configure: Invalid surface`. This is an environment limitation of
  the service-session container, not the DAW path. Final Windows GUI/input
  testing must be done on a real Windows desktop/DAW.

### macOS (universal, iced 0.14 / patched baseview)

- `cargo check` passes on miniw.
- mac packer builds AU/VST3/CLAP universal (`x86_64 arm64`), audio smoke passes
  (1 kHz sine, RMS 0.534, no non-finite output).
- A minimal CLAP/Cocoa host creates the editor, sets the NSView parent, and
  selects wgpu **Metal** (`Intel(R) UHD Graphics 630`) **without the
  displayLink panic**.
- `gui.show` in nih-plug's CLAP wrapper is a stub returning false for embedded
  editors; the editor is shown by `Editor::spawn`/`window.show`.

The mac build host has no DAW, so the final interactive visual check has to be
done in a real host. The AU audio smoke passes; `auval` cannot see newly
installed AUs because `miniw`'s `AudioComponentRegistrar` cache is stale — log
out/reboot or `sudo killall -9 AudioComponentRegistrar` to refresh. VST3/CLAP
are unaffected.

## Known limitations

- The editor size is fixed at 1024×640 (`Editor::size`); host-driven resizing is
  not implemented.
- Windows GUI runtime could not be exercised in the build container because it
  runs in a service session with only the Microsoft Basic Render Driver; a real
  Windows desktop/DAW is needed for the final wgpu/swapchain check.
- `rustomp.toml` says `gui = false` because this is a hand-written editor, not
  the rustomp egui panel; the `gui` Cargo feature is enabled manually.
- The packer's `scripts/verify.sh` needed a local SIGPIPE fix for large VST3
  binaries (`readelf | grep -q` under `pipefail`). That file lives in
  `.deps/rustomp-linux-plugin`, not in this project.
- AU discovery on the miniw build machine needs an AudioComponentRegistrar
  refresh (see above).

## Windows 1x GUI assets

The design assets are 2x (`background_2x.webp` 2048×1280; K1 451×447;
K2 467×409; K3 165×164; toggle 406×452) so they are pixel-exact on Retina
macOS, where the window scale factor is 2. The tube frame videos are already
1x (360×640).

On Windows at 1x logical scaling this mixed set produced enlarged rectangular
background/tile patches: the 2x textures were drawn at their native pixel size
while the widget boxes stayed at 1x. The fix is a Windows-only 1x asset set:

- `gui/app/assets/ui_1x/` — background 1024×640, K1/K2/K3/toggle at 1x;
- `gui/app/assets/spot_1x/` — spotlight images 1024×640.

`plugin/src/gui_shared/frames.rs` and `gui/app/src/frames.rs` select these via
`cfg(target_os = "windows")` macros. `scripts/build-1x-assets.sh` regenerates
the 1x files from the 2x originals, and
`scripts/patch-windows-assets.py` reapplies the table patch after
`scripts/regen.sh` runs `rustomp-gen`.

Verified on Windows 10 22H2 at 100% display scaling: the standalone editor
renders with the intended panel layout (no enlarged patches).
