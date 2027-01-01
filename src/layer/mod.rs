use std::ffi::c_void;
use std::ptr;
use wlr_sys::{wayland_sys::server::*, *};

macro_rules! container_of {
    ($ptr:expr, $type:ty, $field:ident) => {{
        let offset = std::mem::offset_of!($type, $field);
        ($ptr as *mut u8).sub(offset) as *mut $type
    }};
}

const ANCHOR_TOP: u32 = 1;
const ANCHOR_BOTTOM: u32 = 2;
const ANCHOR_LEFT: u32 = 4;
const ANCHOR_RIGHT: u32 = 8;

unsafe fn init_listener(notify: unsafe extern "C" fn(*mut wl_listener, *mut c_void)) -> wl_listener {
    wl_listener {
        link: wl_list {
            prev: ptr::null_mut(),
            next: ptr::null_mut(),
        },
        notify,
    }
}

#[repr(C)]
pub struct LayerSurface {
    pub wlr_layer: *mut wlr_layer_surface_v1,
    pub seat: *mut wlr_seat,
    pub output_layout: *mut wlr_output_layout,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub map: wl_listener,
    pub commit: wl_listener,
    pub destroy: wl_listener,
    pub layers_ptr: *mut Vec<*mut LayerSurface>,
}

#[repr(C)]
pub struct LayerManager {
    pub layer_shell: *mut wlr_layer_shell_v1,
    pub seat: *mut wlr_seat,
    pub output_layout: *mut wlr_output_layout,
    pub layers: Vec<*mut LayerSurface>,
    pub new_surface: wl_listener,
}

impl LayerManager {
    pub unsafe fn new(
        display: *mut wl_display,
        seat: *mut wlr_seat,
        output_layout: *mut wlr_output_layout,
    ) -> Self {
        unsafe {
            // Wersja 4 protokołu zwlr_layer_shell_v1
            let layer_shell = wlr_layer_shell_v1_create(display, 4);
            assert!(!layer_shell.is_null(), "failed to create wlr_layer_shell_v1");

            Self {
                layer_shell,
                seat,
                output_layout,
                layers: Vec::new(),
                new_surface: init_listener(handle_new_layer_surface),
            }
        }
    }

    pub unsafe fn attach(&mut self) {
        unsafe {
            wl_signal_add(
                &mut (*self.layer_shell).events.new_surface,
                &mut self.new_surface,
            );
        }
    }
}

unsafe extern "C" fn handle_layer_commit(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let layer = container_of!(listener, LayerSurface, commit);
        let wlr_layer = (*layer).wlr_layer;
        let state = &(*wlr_layer).current;

        let mut out_w = 1280;
        let mut out_h = 720;
        if !(*wlr_layer).output.is_null() {
            out_w = (*(*wlr_layer).output).width;
            out_h = (*(*wlr_layer).output).height;
        }

        let width = if state.desired_width == 0 {
            out_w as u32
        } else {
            state.desired_width
        };

        let height = if state.desired_height == 0 {
            out_h as u32
        } else {
            state.desired_height
        };

        let anchor = state.anchor;
        let top = (anchor & ANCHOR_TOP) != 0;
        let bottom = (anchor & ANCHOR_BOTTOM) != 0;
        let left = (anchor & ANCHOR_LEFT) != 0;
        let right = (anchor & ANCHOR_RIGHT) != 0;

        (*layer).x = if left {
            state.margin.left
        } else if right {
            out_w - width as i32 - state.margin.right
        } else {
            (out_w - width as i32) / 2
        };

        (*layer).y = if top {
            state.margin.top
        } else if bottom {
            out_h - height as i32 - state.margin.bottom
        } else {
            (out_h - height as i32) / 2
        };

        if (*wlr_layer).initial_commit || (*layer).width != width || (*layer).height != height {
            (*layer).width = width;
            (*layer).height = height;
            wlr_layer_surface_v1_configure(wlr_layer, width, height);
        }
    }
}

unsafe extern "C" fn handle_layer_map(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let layer = container_of!(listener, LayerSurface, map);
        let wlr_layer = (*layer).wlr_layer;

        if (*wlr_layer).current.keyboard_interactive
            != zwlr_layer_surface_v1_keyboard_interactivity::ZWLR_LAYER_SURFACE_V1_KEYBOARD_INTERACTIVITY_NONE
        {
            let keyboard = wlr_seat_get_keyboard((*layer).seat);
            if !keyboard.is_null() {
                wlr_seat_keyboard_notify_enter(
                    (*layer).seat,
                    (*wlr_layer).surface,
                    (*keyboard).keycodes.as_ptr(),
                    (*keyboard).num_keycodes,
                    &(*keyboard).modifiers,
                );
            }
        }
        println!("Layer surface mapped!");
    }
}

unsafe extern "C" fn handle_layer_destroy(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let layer = container_of!(listener, LayerSurface, destroy);
        wl_list_remove(&mut (*layer).map.link);
        wl_list_remove(&mut (*layer).commit.link);
        wl_list_remove(&mut (*layer).destroy.link);

        let list = &mut *(*layer).layers_ptr;
        list.retain(|&ptr| ptr != layer);

        drop(Box::from_raw(layer));
        println!("Layer surface destroyed");
    }
}

unsafe extern "C" fn handle_new_layer_surface(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let manager = container_of!(listener, LayerManager, new_surface);
        let wlr_layer = data as *mut wlr_layer_surface_v1;
        let surface = (*wlr_layer).surface;

        if (*wlr_layer).output.is_null() {
            let output = wlr_output_layout_get_center_output((*manager).output_layout);
            (*wlr_layer).output = output;
        }

        println!("New layer-shell surface created!");

        let layer = Box::into_raw(Box::new(LayerSurface {
            wlr_layer,
            seat: (*manager).seat,
            output_layout: (*manager).output_layout,
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            map: init_listener(handle_layer_map),
            commit: init_listener(handle_layer_commit),
            destroy: init_listener(handle_layer_destroy),
            layers_ptr: &mut (*manager).layers,
        }));

        (*manager).layers.push(layer);

        wl_signal_add(&mut (*surface).events.map, &mut (*layer).map);
        wl_signal_add(&mut (*surface).events.commit, &mut (*layer).commit);
        wl_signal_add(&mut (*wlr_layer).events.destroy, &mut (*layer).destroy);
    }
}
