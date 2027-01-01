pub mod cursor;
pub mod keyboard;
pub mod selection;

use crate::config::Keybind;
use crate::container_of;
use crate::server::init_listener;
use crate::tiling::TilingManager;
use crate::xdg::toplevel::Toplevel;
use std::ffi::c_void;
use std::ptr;
use wlr_sys::{wayland_sys::server::*, *};

#[repr(C)]
pub struct InputManager {
    pub display: *mut wl_display,
    pub seat: *mut wlr_seat,
    pub cursor: *mut wlr_cursor,
    pub cursor_mgr: *mut wlr_xcursor_manager,
    pub keybinds: Vec<Keybind>,
    pub tiling_ptr: *mut TilingManager,
    pub toplevels_ptr: *mut Vec<*mut Toplevel>,
    pub new_input: wl_listener,
    pub cursor_motion: wl_listener,
    pub cursor_motion_absolute: wl_listener,
    pub cursor_button: wl_listener,
    pub cursor_axis: wl_listener,
    pub cursor_frame: wl_listener,
    pub request_cursor: wl_listener,
    pub request_selection: wl_listener,
    pub request_primary_selection: wl_listener,
}

impl InputManager {
    pub unsafe fn new(
        display: *mut wl_display,
        output_layout: *mut wlr_output_layout,
        keybinds: Vec<Keybind>,
    ) -> Self {
        unsafe {
            let seat = wlr_seat_create(display, c"seat0".as_ptr());
            assert!(!seat.is_null(), "failed to create wlr_seat");

            let cursor = wlr_cursor_create();
            assert!(!cursor.is_null(), "failed to create wlr_cursor");
            wlr_cursor_attach_output_layout(cursor, output_layout);

            let cursor_mgr = wlr_xcursor_manager_create(ptr::null(), 24);
            assert!(!cursor_mgr.is_null(), "failed to create wlr_xcursor_manager");
            wlr_xcursor_manager_load(cursor_mgr, 1.0);
            wlr_cursor_set_xcursor(cursor, cursor_mgr, c"left_ptr".as_ptr());

            Self {
                display,
                seat,
                cursor,
                cursor_mgr,
                keybinds,
                tiling_ptr: ptr::null_mut(),
                toplevels_ptr: ptr::null_mut(),
                new_input: init_listener(handle_new_input),
                cursor_motion: init_listener(cursor::handle_motion),
                cursor_motion_absolute: init_listener(cursor::handle_motion_absolute),
                cursor_button: init_listener(cursor::handle_button),
                cursor_axis: init_listener(cursor::handle_axis),
                cursor_frame: init_listener(cursor::handle_frame),
                request_cursor: init_listener(cursor::handle_request_cursor),
                request_selection: init_listener(selection::handle_set_selection),
                request_primary_selection: init_listener(selection::handle_set_primary),
            }
        }
    }

    pub unsafe fn attach(&mut self, backend: *mut wlr_backend) {
        unsafe {
            wl_signal_add(&mut (*backend).events.new_input, &mut self.new_input);
            cursor::attach(self);
            selection::attach(self);
        }
    }
}

unsafe extern "C" fn handle_new_input(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let manager = container_of!(listener, InputManager, new_input);
        let device = data as *mut wlr_input_device;

        match (*device).type_ {
            wlr_input_device_type::WLR_INPUT_DEVICE_KEYBOARD => {
                keyboard::attach(manager, device);
            }
            wlr_input_device_type::WLR_INPUT_DEVICE_POINTER => {
                wlr_cursor_attach_input_device((*manager).cursor, device);
            }
            _ => {}
        }

        wlr_seat_set_capabilities((*manager).seat, 1 | 2);
    }
}
