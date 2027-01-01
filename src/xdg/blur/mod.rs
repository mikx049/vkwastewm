pub mod protocol;

use protocol::{ORG_KDE_KWIN_BLUR_INTERFACE, ORG_KDE_KWIN_BLUR_MANAGER_INTERFACE};
use std::ffi::c_void;
use std::ptr;
use wlr_sys::{wayland_sys::server::*, *};

#[repr(C)]
struct BlurManagerVtable {
    create: unsafe extern "C" fn(*mut wl_client, *mut wl_resource, u32, *mut wl_resource),
    unset: unsafe extern "C" fn(*mut wl_client, *mut wl_resource, *mut wl_resource),
}

#[repr(C)]
struct BlurVtable {
    commit: unsafe extern "C" fn(*mut wl_client, *mut wl_resource),
    set_region: unsafe extern "C" fn(*mut wl_client, *mut wl_resource, *mut wl_resource),
    release: unsafe extern "C" fn(*mut wl_client, *mut wl_resource),
}

static MANAGER_IMPL: BlurManagerVtable = BlurManagerVtable {
    create: handle_manager_create,
    unset: handle_manager_unset,
};

static BLUR_IMPL: BlurVtable = BlurVtable {
    commit: handle_blur_commit,
    set_region: handle_blur_set_region,
    release: handle_blur_release,
};

struct BlurState {
    surface: *mut wlr_surface,
    pending: bool,
    manager: *mut BlurManager,
}

pub struct BlurManager {
    pub global: *mut wl_global,
    pub blurred_surfaces: Vec<*mut wlr_surface>,
}

impl BlurManager {
    pub unsafe fn new(display: *mut wl_display) -> Box<Self> {
        unsafe {
            let mut mgr = Box::new(Self {
                global: ptr::null_mut(),
                blurred_surfaces: Vec::new(),
            });

            let mgr_ptr = &mut *mgr as *mut BlurManager;
            mgr.global = wl_global_create(
                display,
                &ORG_KDE_KWIN_BLUR_MANAGER_INTERFACE,
                1,
                mgr_ptr as *mut c_void,
                bind_blur_manager,
            );
            assert!(!mgr.global.is_null(), "failed to create blur manager global");
            mgr
        }
    }

    pub fn is_blurred(&self, surface: *mut wlr_surface) -> bool {
        self.blurred_surfaces.contains(&surface)
    }

    pub fn remove_surface(&mut self, surface: *mut wlr_surface) {
        self.blurred_surfaces.retain(|&s| s != surface);
    }
}

impl Drop for BlurManager {
    fn drop(&mut self) {
        unsafe {
            if !self.global.is_null() {
                wl_global_destroy(self.global);
            }
        }
    }
}

unsafe extern "C" fn bind_blur_manager(
    client: *mut wl_client,
    data: *mut c_void,
    version: u32,
    id: u32,
) {
    unsafe {
        let res = wl_resource_create(client, &ORG_KDE_KWIN_BLUR_MANAGER_INTERFACE, version as i32, id);
        if !res.is_null() {
            wl_resource_set_implementation(
                res,
                &MANAGER_IMPL as *const _ as *const c_void,
                data,
                None,
            );
        }
    }
}

unsafe extern "C" fn handle_manager_create(
    client: *mut wl_client,
    resource: *mut wl_resource,
    id: u32,
    surface_res: *mut wl_resource,
) {
    unsafe {
        let mgr = wl_resource_get_user_data(resource) as *mut BlurManager;
        let surface = wlr_surface_from_resource(surface_res);
        if surface.is_null() {
            return;
        }

        let blur_res = wl_resource_create(client, &ORG_KDE_KWIN_BLUR_INTERFACE, 1, id);
        if blur_res.is_null() {
            return;
        }

        let state = Box::into_raw(Box::new(BlurState {
            surface,
            pending: true,
            manager: mgr,
        }));

        wl_resource_set_implementation(
            blur_res,
            &BLUR_IMPL as *const _ as *const c_void,
            state as *mut c_void,
            Some(destroy_blur_resource),
        );
    }
}

unsafe extern "C" fn handle_manager_unset(
    _client: *mut wl_client,
    resource: *mut wl_resource,
    surface_res: *mut wl_resource,
) {
    unsafe {
        let mgr = &mut *(wl_resource_get_user_data(resource) as *mut BlurManager);
        let surface = wlr_surface_from_resource(surface_res);
        if !surface.is_null() {
            mgr.remove_surface(surface);
        }
    }
}

unsafe extern "C" fn handle_blur_commit(_client: *mut wl_client, resource: *mut wl_resource) {
    unsafe {
        let state = &*(wl_resource_get_user_data(resource) as *const BlurState);
        let mgr = &mut *state.manager;
        if state.pending {
            if !mgr.blurred_surfaces.contains(&state.surface) {
                mgr.blurred_surfaces.push(state.surface);
            }
        } else {
            mgr.remove_surface(state.surface);
        }
    }
}

unsafe extern "C" fn handle_blur_set_region(
    _client: *mut wl_client,
    resource: *mut wl_resource,
    _region_res: *mut wl_resource,
) {
    unsafe {
        let state = &mut *(wl_resource_get_user_data(resource) as *mut BlurState);
        state.pending = true;
    }
}

unsafe extern "C" fn handle_blur_release(_client: *mut wl_client, resource: *mut wl_resource) {
    unsafe {
        wl_resource_destroy(resource);
    }
}

unsafe extern "C" fn destroy_blur_resource(resource: *mut wl_resource) {
    unsafe {
        let ptr = wl_resource_get_user_data(resource) as *mut BlurState;
        if !ptr.is_null() {
            let state = Box::from_raw(ptr);
            (*state.manager).remove_surface(state.surface);
        }
    }
}
