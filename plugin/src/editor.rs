// SPDX-License-Identifier: GPL-3.0-or-later

//! nih-plug editor adapter for the iced 0.14 + iced_baseview GUI.
//!
//! `Editor::spawn` is called by the host on its GUI thread. baseview creates
//! the child window under the host's parent (X11, NSView or Win32 HWND) and
//! iced_baseview drives the iced program from the host's window loop. The
//! returned guard owns the baseview window and closes it when the host drops
//! the editor handle.

use std::any::Any;
use std::num::{NonZeroIsize, NonZeroU32};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use nih_plug::prelude::{Editor, GuiContext, ParentWindowHandle};
use raw_window_handle::{
    AppKitWindowHandle, HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle,
    WindowHandle, XcbWindowHandle,
};

use crate::generated::params::PluginParams;

/// Called by the generated `plugin_impl.rs` when the `gui` feature is enabled.
pub fn make(
    params: Arc<PluginParams>,
    _activity: Arc<std::sync::atomic::AtomicU32>,
) -> Option<Box<dyn Editor>> {
    Some(Box::new(IcedBaseviewEditor {
        params,
        params_dirty: Arc::new(AtomicBool::new(false)),
    }))
}

struct IcedBaseviewEditor {
    params: Arc<PluginParams>,
    params_dirty: Arc<AtomicBool>,
}

impl Editor for IcedBaseviewEditor {
    fn spawn(
        &self,
        parent: ParentWindowHandle,
        context: Arc<dyn GuiContext>,
    ) -> Box<dyn Any + Send> {
        let parent = baseview_parent(parent);
        let shutdown = Arc::new(AtomicBool::new(false));

        let window = match crate::gui14::create_window(
            self.params.clone(),
            context,
            self.params_dirty.clone(),
            shutdown.clone(),
            parent,
        ) {
            Ok(window) => window,
            Err(error) => {
                eprintln!("Tube Heater GUI failed to create: {error}");
                return Box::new(IcedBaseviewGuard {
                    window: None,
                    shutdown,
                });
            }
        };

        if let Err(error) = window.show() {
            eprintln!("Tube Heater GUI failed to show: {error}");
        }

        Box::new(IcedBaseviewGuard {
            window: Some(window),
            shutdown,
        })
    }

    fn size(&self) -> (u32, u32) {
        (
            crate::gui14::app::WINDOW_W as u32,
            crate::gui14::app::WINDOW_H as u32,
        )
    }

    fn set_scale_factor(&self, _factor: f32) -> bool {
        // baseview handles the native HiDPI/DPR scale factor.
        false
    }

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {
        self.params_dirty.store(true, Ordering::Relaxed);
    }

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {
        self.params_dirty.store(true, Ordering::Relaxed);
    }

    fn param_values_changed(&self) {
        self.params_dirty.store(true, Ordering::Relaxed);
    }
}

/// Owns the baseview window for as long as the host keeps the editor open.
struct IcedBaseviewGuard {
    window: Option<iced_baseview::baseview::Window>,
    shutdown: Arc<AtomicBool>,
}

// `baseview::Window` is !Send because it owns a platform window handle. The
// host may move/drop the editor handle on its GUI thread; baseview's own
// window lifetime is still tied to this guard.
#[allow(unsafe_code)]
unsafe impl Send for IcedBaseviewGuard {}

impl Drop for IcedBaseviewGuard {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        drop(self.window.take());
    }
}

/// Adapter from nih-plug's raw parent handle (raw-window-handle 0.5-style enum)
/// to baseview's `ParentWindowHandle`, which is built from `HasWindowHandle`.
struct NihParentHandle(ParentWindowHandle);

#[allow(unsafe_code)]
impl HasWindowHandle for NihParentHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = match self.0 {
            ParentWindowHandle::X11Window(id) => {
                let id = NonZeroU32::new(id).ok_or(HandleError::Unavailable)?;
                RawWindowHandle::Xcb(XcbWindowHandle::new(id))
            }
            ParentWindowHandle::AppKitNsView(ptr) => {
                let ptr = NonNull::new(ptr).ok_or(HandleError::Unavailable)?;
                RawWindowHandle::AppKit(AppKitWindowHandle::new(ptr))
            }
            ParentWindowHandle::Win32Hwnd(ptr) => {
                let hwnd = NonZeroIsize::new(ptr as isize).ok_or(HandleError::Unavailable)?;
                RawWindowHandle::Win32(Win32WindowHandle::new(hwnd))
            }
        };

        // The raw handle is supplied by the host and remains valid for the
        // lifetime of the editor parent relationship.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

fn baseview_parent(
    parent: ParentWindowHandle,
) -> Option<iced_baseview::baseview::ParentWindowHandle> {
    let present = match parent {
        ParentWindowHandle::X11Window(id) => id != 0,
        ParentWindowHandle::AppKitNsView(ptr) => !ptr.is_null(),
        ParentWindowHandle::Win32Hwnd(ptr) => !ptr.is_null(),
    };
    if !present {
        return None;
    }

    let wrapper = NihParentHandle(parent);
    Some(iced_baseview::baseview::ParentWindowHandle::from_window(
        &wrapper,
    ))
}
