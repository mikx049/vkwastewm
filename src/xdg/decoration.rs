use crate::container_of;
use crate::server::init_listener;
use std::ffi::c_void;
use wlr_sys::{wayland_sys::server::*, *};

#[repr(C)]
pub struct Decoration {
    pub wlr_deco: *mut wlr_xdg_toplevel_decoration_v1,
    pub request_mode: wl_listener,
    pub destroy: wl_listener,
}

unsafe fn apply_server_side(wlr_deco: *mut wlr_xdg_toplevel_decoration_v1) {
    unsafe {
        let toplevel = (*wlr_deco).toplevel;
        if toplevel.is_null() || (*toplevel).base.is_null() {
            return;
        }
        if (*(*toplevel).base).initialized {
            wlr_xdg_toplevel_decoration_v1_set_mode(
                wlr_deco,
                wlr_xdg_toplevel_decoration_v1_mode::WLR_XDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE,
            );
        }
    }
}

unsafe extern "C" fn handle_deco_request_mode(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let deco = container_of!(listener, Decoration, request_mode);
        apply_server_side((*deco).wlr_deco);
    }
}

unsafe extern "C" fn handle_deco_destroy(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let deco = container_of!(listener, Decoration, destroy);
        wl_list_remove(&mut (*deco).request_mode.link);
        wl_list_remove(&mut (*deco).destroy.link);
        drop(Box::from_raw(deco));
    }
}

pub unsafe extern "C" fn handle_new_decoration(_listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let wlr_deco = data as *mut wlr_xdg_toplevel_decoration_v1;

        let deco = Box::into_raw(Box::new(Decoration {
            wlr_deco,
            request_mode: init_listener(handle_deco_request_mode),
            destroy: init_listener(handle_deco_destroy),
        }));

        wl_signal_add(
            &mut (*wlr_deco).events.request_mode,
            &mut (*deco).request_mode,
        );
        wl_signal_add(&mut (*wlr_deco).events.destroy, &mut (*deco).destroy);

        apply_server_side(wlr_deco);
    }
}
