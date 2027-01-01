use super::frame::handle_output_frame;
use super::{init_listener, Server};
use crate::container_of;
use std::ffi::{c_void, CStr};
use wlr_sys::{wayland_sys::server::*, *};

#[repr(C)]
pub struct Output {
    pub wlr_output: *mut wlr_output,
    pub server: *mut Server,
    pub frame: wl_listener,
    pub destroy: wl_listener,
}

unsafe extern "C" fn handle_output_destroy(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let output = container_of!(listener, Output, destroy);
        wl_list_remove(&mut (*output).frame.link);
        wl_list_remove(&mut (*output).destroy.link);
        drop(Box::from_raw(output));
    }
}

pub unsafe extern "C" fn handle_new_output(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let server = container_of!(listener, Server, new_output);
        let wlr_out = data as *mut wlr_output;

        let name = CStr::from_ptr((*wlr_out).name).to_str().unwrap_or("unknown");
        println!("Configuring monitor: {}", name);

        wlr_output_init_render(wlr_out, (*server).allocator, (*server).vk.wlr_renderer);

        let mut state: wlr_output_state = std::mem::zeroed();
        wlr_output_state_init(&mut state);
        wlr_output_state_set_enabled(&mut state, true);
        if let Some(mode) = wlr_output_preferred_mode(wlr_out).as_mut() {
            wlr_output_state_set_mode(&mut state, mode);
        }
        wlr_output_commit_state(wlr_out, &state);
        wlr_output_state_finish(&mut state);

        wlr_output_layout_add_auto((*server).output_layout, wlr_out);
        wlr_xcursor_manager_load((*server).input.cursor_mgr, (*wlr_out).scale);
        wlr_cursor_set_xcursor((*server).input.cursor, (*server).input.cursor_mgr, c"left_ptr".as_ptr());

        let output = Box::into_raw(Box::new(Output {
            wlr_output: wlr_out,
            server,
            frame: init_listener(handle_output_frame),
            destroy: init_listener(handle_output_destroy),
        }));

        wl_signal_add(&mut (*wlr_out).events.frame, &mut (*output).frame);
        wl_signal_add(&mut (*wlr_out).events.destroy, &mut (*output).destroy);
    }
}
