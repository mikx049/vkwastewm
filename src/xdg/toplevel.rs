use super::blur::BlurManager;
use super::manager_from_new_toplevel;
use crate::container_of;
use crate::server::init_listener;
use std::ffi::c_void;
use wlr_sys::{wayland_sys::server::*, *};

#[repr(C)]
pub struct Toplevel {
    pub xdg_toplevel: *mut wlr_xdg_toplevel,
    pub seat: *mut wlr_seat,
    pub x: i32,
    pub y: i32,
    pub map: wl_listener,
    pub commit: wl_listener,
    pub destroy: wl_listener,
    pub toplevels_ptr: *mut Vec<*mut Toplevel>,
    pub blur_ptr: *mut BlurManager,
}

unsafe extern "C" fn handle_toplevel_commit(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let toplevel = container_of!(listener, Toplevel, commit);
        let xdg_toplevel = (*toplevel).xdg_toplevel;
        let base = (*xdg_toplevel).base;

        if (*base).initial_commit {
            wlr_xdg_toplevel_set_tiled(xdg_toplevel, 1 | 2 | 4 | 8);
            wlr_xdg_toplevel_set_size(xdg_toplevel, 800, 600);
            wlr_xdg_surface_schedule_configure(base);
        }
    }
}

unsafe extern "C" fn handle_toplevel_map(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let toplevel = container_of!(listener, Toplevel, map);
        let surface = (*(*(*toplevel).xdg_toplevel).base).surface;

        let keyboard = wlr_seat_get_keyboard((*toplevel).seat);
        if !keyboard.is_null() {
            wlr_seat_keyboard_notify_enter(
                (*toplevel).seat,
                surface,
                (*keyboard).keycodes.as_ptr(),
                (*keyboard).num_keycodes,
                &(*keyboard).modifiers,
            );
        }
        wlr_xdg_toplevel_set_activated((*toplevel).xdg_toplevel, true);
    }
}

unsafe extern "C" fn handle_toplevel_destroy(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let toplevel = container_of!(listener, Toplevel, destroy);
        let surface = (*(*(*toplevel).xdg_toplevel).base).surface;

        if !(*toplevel).blur_ptr.is_null() {
            (*(*toplevel).blur_ptr).remove_surface(surface);
        }

        wl_list_remove(&mut (*toplevel).map.link);
        wl_list_remove(&mut (*toplevel).commit.link);
        wl_list_remove(&mut (*toplevel).destroy.link);

        let list = &mut *(*toplevel).toplevels_ptr;
        list.retain(|&ptr| ptr != toplevel);

        drop(Box::from_raw(toplevel));
    }
}

pub unsafe extern "C" fn handle_new_toplevel(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let manager = manager_from_new_toplevel(listener);
        let xdg_toplevel = data as *mut wlr_xdg_toplevel;
        let base = (*xdg_toplevel).base;
        let surface = (*base).surface;

        let toplevel = Box::into_raw(Box::new(Toplevel {
            xdg_toplevel,
            seat: (*manager).seat,
            x: 100,
            y: 100,
            map: init_listener(handle_toplevel_map),
            commit: init_listener(handle_toplevel_commit),
            destroy: init_listener(handle_toplevel_destroy),
            toplevels_ptr: &mut (*manager).toplevels,
            blur_ptr: &mut *(*manager).blur,
        }));

        (*manager).toplevels.push(toplevel);

        wl_signal_add(&mut (*surface).events.map, &mut (*toplevel).map);
        wl_signal_add(&mut (*surface).events.commit, &mut (*toplevel).commit);
        wl_signal_add(
            &mut (*xdg_toplevel).events.destroy,
            &mut (*toplevel).destroy,
        );
    }
}
