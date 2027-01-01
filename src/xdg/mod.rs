pub mod blur;
pub mod decoration;
pub mod toplevel;

use crate::container_of;
use crate::server::init_listener;
use blur::BlurManager;
use decoration::handle_new_decoration;
use toplevel::{handle_new_toplevel, Toplevel};
use wlr_sys::{wayland_sys::server::*, *};

#[repr(C)]
pub struct XdgManager {
    pub xdg_shell: *mut wlr_xdg_shell,
    pub deco_mgr: *mut wlr_xdg_decoration_manager_v1,
    pub server_deco_mgr: *mut wlr_server_decoration_manager,
    pub blur: Box<BlurManager>,
    pub seat: *mut wlr_seat,
    pub toplevels: Vec<*mut Toplevel>,
    pub new_toplevel: wl_listener,
    pub new_decoration: wl_listener,
}

impl XdgManager {
    pub unsafe fn new(
        display: *mut wl_display,
        renderer: *mut wlr_renderer,
        seat: *mut wlr_seat,
    ) -> Self {
        unsafe {
            wlr_compositor_create(display, 6, renderer);
            wlr_subcompositor_create(display);
            wlr_data_device_manager_create(display);
            wlr_primary_selection_v1_device_manager_create(display);
            wlr_data_control_manager_v1_create(display);

            let xdg_shell = wlr_xdg_shell_create(display, 6);
            assert!(!xdg_shell.is_null(), "failed to create wlr_xdg_shell");

            let deco_mgr = wlr_xdg_decoration_manager_v1_create(display);
            assert!(!deco_mgr.is_null(), "failed to create decoration manager");

            let server_deco_mgr = wlr_server_decoration_manager_create(display);
            assert!(
                !server_deco_mgr.is_null(),
                "failed to create server decoration manager"
            );
            wlr_server_decoration_manager_set_default_mode(
                server_deco_mgr,
                wlr_server_decoration_manager_mode::WLR_SERVER_DECORATION_MANAGER_MODE_SERVER.0,
            );

            let blur = BlurManager::new(display);

            Self {
                xdg_shell,
                deco_mgr,
                server_deco_mgr,
                blur,
                seat,
                toplevels: Vec::new(),
                new_toplevel: init_listener(handle_new_toplevel),
                new_decoration: init_listener(handle_new_decoration),
            }
        }
    }

    pub unsafe fn attach(&mut self) {
        unsafe {
            wl_signal_add(
                &mut (*self.xdg_shell).events.new_toplevel,
                &mut self.new_toplevel,
            );
            wl_signal_add(
                &mut (*self.deco_mgr).events.new_toplevel_decoration,
                &mut self.new_decoration,
            );
        }
    }
}

pub(super) unsafe fn manager_from_new_toplevel(listener: *mut wl_listener) -> *mut XdgManager {
    unsafe { container_of!(listener, XdgManager, new_toplevel) }
}
