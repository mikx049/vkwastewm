use super::InputManager;
use crate::container_of;
use std::ffi::c_void;
use wlr_sys::{wayland_sys::server::*, *};

pub unsafe fn attach(mgr: &mut InputManager) {
    unsafe {
        wl_signal_add(&mut (*mgr.seat).events.request_set_selection, &mut mgr.request_selection);
        wl_signal_add(
            &mut (*mgr.seat).events.request_set_primary_selection,
            &mut mgr.request_primary_selection,
        );
    }
}

pub unsafe extern "C" fn handle_set_selection(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, request_selection);
        let ev = &*(data as *const wlr_seat_request_set_selection_event);
        wlr_seat_set_selection((*mgr).seat, ev.source, ev.serial);
    }
}

pub unsafe extern "C" fn handle_set_primary(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, request_primary_selection);
        let ev = &*(data as *const wlr_seat_request_set_primary_selection_event);
        wlr_seat_set_primary_selection((*mgr).seat, ev.source, ev.serial);
    }
}
