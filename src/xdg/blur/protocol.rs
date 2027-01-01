use std::ptr;
use wlr_sys::*;

unsafe extern "C" {
    static wl_surface_interface: wl_interface;
    static wl_region_interface: wl_interface;
}

#[repr(transparent)]
struct SyncTypes<const N: usize>([*const wl_interface; N]);
unsafe impl<const N: usize> Sync for SyncTypes<N> {}

#[repr(transparent)]
struct SyncMessages<const N: usize>([wl_message; N]);
unsafe impl<const N: usize> Sync for SyncMessages<N> {}

static CREATE_TYPES: SyncTypes<2> =
    SyncTypes([&ORG_KDE_KWIN_BLUR_INTERFACE, unsafe { &wl_surface_interface }]);

static UNSET_TYPES: SyncTypes<1> = SyncTypes([unsafe { &wl_surface_interface }]);

static REGION_TYPES: SyncTypes<1> = SyncTypes([unsafe { &wl_region_interface }]);

static MANAGER_REQUESTS: SyncMessages<2> = SyncMessages([
    wl_message {
        name: c"create".as_ptr(),
        signature: c"no".as_ptr(),
        types: CREATE_TYPES.0.as_ptr(),
    },
    wl_message {
        name: c"unset".as_ptr(),
        signature: c"o".as_ptr(),
        types: UNSET_TYPES.0.as_ptr(),
    },
]);

static BLUR_REQUESTS: SyncMessages<3> = SyncMessages([
    wl_message {
        name: c"commit".as_ptr(),
        signature: c"".as_ptr(),
        types: ptr::null(),
    },
    wl_message {
        name: c"set_region".as_ptr(),
        signature: c"?o".as_ptr(),
        types: REGION_TYPES.0.as_ptr(),
    },
    wl_message {
        name: c"release".as_ptr(),
        signature: c"".as_ptr(),
        types: ptr::null(),
    },
]);

pub static ORG_KDE_KWIN_BLUR_INTERFACE: wl_interface = wl_interface {
    name: c"org_kde_kwin_blur".as_ptr(),
    version: 1,
    request_count: BLUR_REQUESTS.0.len() as i32,
    requests: BLUR_REQUESTS.0.as_ptr(),
    event_count: 0,
    events: ptr::null(),
};

pub static ORG_KDE_KWIN_BLUR_MANAGER_INTERFACE: wl_interface = wl_interface {
    name: c"org_kde_kwin_blur_manager".as_ptr(),
    version: 1,
    request_count: MANAGER_REQUESTS.0.len() as i32,
    requests: MANAGER_REQUESTS.0.as_ptr(),
    event_count: 0,
    events: ptr::null(),
};
