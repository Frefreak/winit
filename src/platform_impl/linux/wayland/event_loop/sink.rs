//! An event loop's sink to deliver events from the Wayland event callbacks.

use std::vec::Drain;

use sctk::reexports::client::protocol::wl_seat::WlSeat;

use crate::event::{DeviceEvent, DeviceId as RootDeviceId, Event, WindowEvent};
use crate::keyboard::ModifiersState;
use crate::platform_impl::platform::DeviceId as PlatformDeviceId;
use crate::window::WindowId as RootWindowId;

use super::{DeviceId, WindowId};

/// Keep the originating proxy and modifiers together across a dispatch batch.
pub type InputSeat = (WlSeat, ModifiersState);

/// An event loop's sink to deliver events from the Wayland event callbacks
/// to the winit's user.
#[derive(Default)]
pub struct EventSink {
    window_events: Vec<(Event<()>, Option<InputSeat>)>,
}

impl EventSink {
    pub fn new() -> Self {
        Default::default()
    }

    /// Return `true` if there're pending events.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.window_events.is_empty()
    }

    /// Add new device event to a queue.
    #[inline]
    pub fn push_device_event(&mut self, event: DeviceEvent, device_id: DeviceId) {
        let event = Event::DeviceEvent {
            event,
            device_id: RootDeviceId(PlatformDeviceId::Wayland(device_id)),
        };
        self.window_events.push((event, None));
    }

    /// Add new window event to a queue.
    #[inline]
    pub fn push_window_event(&mut self, event: WindowEvent, window_id: WindowId) {
        let event = Event::WindowEvent { event, window_id: RootWindowId(window_id) };
        self.window_events.push((event, None));
    }

    pub fn push_input_event(
        &mut self,
        event: WindowEvent,
        window_id: WindowId,
        seat: &WlSeat,
        modifiers: ModifiersState,
    ) {
        let event = Event::WindowEvent { event, window_id: RootWindowId(window_id) };
        self.window_events.push((event, Some((seat.clone(), modifiers))));
    }

    #[inline]
    pub fn append(&mut self, other: &mut Self) {
        self.window_events.append(&mut other.window_events);
    }

    #[inline]
    pub fn drain(&mut self) -> Drain<'_, (Event<()>, Option<InputSeat>)> {
        self.window_events.drain(..)
    }
}
