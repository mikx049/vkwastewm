use super::InputManager;
use crate::container_of;
use std::ffi::c_void;
use wlr_sys::{wayland_sys::server::*, *};

pub unsafe fn attach(mgr: &mut InputManager) {
    unsafe {
        wl_signal_add(&mut (*mgr.cursor).events.motion, &mut mgr.cursor_motion);
        wl_signal_add(&mut (*mgr.cursor).events.motion_absolute, &mut mgr.cursor_motion_absolute);
        wl_signal_add(&mut (*mgr.cursor).events.button, &mut mgr.cursor_button);
        wl_signal_add(&mut (*mgr.cursor).events.axis, &mut mgr.cursor_axis);
        wl_signal_add(&mut (*mgr.cursor).events.frame, &mut mgr.cursor_frame);
        wl_signal_add(&mut (*mgr.seat).events.request_set_cursor, &mut mgr.request_cursor);
    }
}

unsafe fn update_pointer_focus(mgr: *mut InputManager, time_msec: u32) {
    unsafe {
        let (cx, cy) = ((*(*mgr).cursor).x, (*(*mgr).cursor).y);
        let mut found_surface: *mut wlr_surface = std::ptr::null_mut();
        let (mut sx, mut sy) = (0.0, 0.0);

        if !(*mgr).toplevels_ptr.is_null() {
            for &win in (*(*mgr).toplevels_ptr).iter().rev() {
                let base = (*(*win).xdg_toplevel).base;
                let surf = wlr_xdg_surface_surface_at(
                    base,
                    cx - (*win).x as f64,
                    cy - (*win).y as f64,
                    &mut sx,
                    &mut sy,
                );
                if !surf.is_null() {
                    found_surface = surf;
                    break;
                }
            }
        }

        if !found_surface.is_null() {
            if (*(*mgr).seat).pointer_state.focused_surface != found_surface {
                wlr_cursor_set_xcursor((*mgr).cursor, (*mgr).cursor_mgr, c"left_ptr".as_ptr());
            }
            wlr_seat_pointer_notify_enter((*mgr).seat, found_surface, sx, sy);
            wlr_seat_pointer_notify_motion((*mgr).seat, time_msec, sx, sy);
        } else {
            wlr_seat_pointer_clear_focus((*mgr).seat);
            wlr_cursor_set_xcursor((*mgr).cursor, (*mgr).cursor_mgr, c"left_ptr".as_ptr());
        }
    }
}

pub unsafe extern "C" fn handle_motion(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, cursor_motion);
        let ev = &*(data as *const wlr_pointer_motion_event);
        wlr_cursor_move((*mgr).cursor, &mut (*ev.pointer).base, ev.delta_x, ev.delta_y);
        update_pointer_focus(mgr, ev.time_msec);
    }
}

pub unsafe extern "C" fn handle_motion_absolute(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, cursor_motion_absolute);
        let ev = &*(data as *const wlr_pointer_motion_absolute_event);
        wlr_cursor_warp_absolute((*mgr).cursor, &mut (*ev.pointer).base, ev.x, ev.y);
        update_pointer_focus(mgr, ev.time_msec);
    }
}

pub unsafe extern "C" fn handle_button(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, cursor_button);
        let ev = &*(data as *const wlr_pointer_button_event);
        update_pointer_focus(mgr, ev.time_msec);
        wlr_seat_pointer_notify_button((*mgr).seat, ev.time_msec, ev.button, ev.state);
    }
}

pub unsafe extern "C" fn handle_axis(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, cursor_axis);
        let ev = &*(data as *const wlr_pointer_axis_event);
        wlr_seat_pointer_notify_axis(
            (*mgr).seat,
            ev.time_msec,
            ev.orientation,
            ev.delta,
            ev.delta_discrete,
            ev.source,
            ev.relative_direction,
        );
    }
}

pub unsafe extern "C" fn handle_frame(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, cursor_frame);
        wlr_seat_pointer_notify_frame((*mgr).seat);
    }
}

pub unsafe extern "C" fn handle_request_cursor(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let mgr = container_of!(listener, InputManager, request_cursor);
        let ev = &*(data as *const wlr_seat_pointer_request_set_cursor_event);
        if (*(*mgr).seat).pointer_state.focused_client == ev.seat_client {
            wlr_cursor_set_surface((*mgr).cursor, ev.surface, ev.hotspot_x, ev.hotspot_y);
        }
    }
}
