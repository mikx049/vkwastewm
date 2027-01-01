pub mod frame;
pub mod output;

use crate::config::Config;
use crate::input::InputManager;
use crate::layer::LayerManager;
use crate::tiling::TilingManager;
use crate::visuals::VisualConfig;
use crate::vulkan::VulkanRenderer;
use crate::xdg::XdgManager;
use output::handle_new_output;
use std::ffi::{c_void, CStr};
use std::ptr;
use wlr_sys::{wayland_sys::server::*, *};

#[macro_export]
macro_rules! container_of {
    ($ptr:expr, $type:ty, $field:ident) => {{
        let offset = std::mem::offset_of!($type, $field);
        ($ptr as *mut u8).sub(offset) as *mut $type
    }};
}

pub unsafe fn init_listener(
    notify: unsafe extern "C" fn(*mut wl_listener, *mut c_void),
) -> wl_listener {
    wl_listener {
        link: wl_list {
            prev: ptr::null_mut(),
            next: ptr::null_mut(),
        },
        notify,
    }
}

#[repr(C)]
pub struct Server {
    pub config: Config,
    pub display: *mut wl_display,
    pub backend: *mut wlr_backend,
    pub allocator: *mut wlr_allocator,
    pub output_layout: *mut wlr_output_layout,
    pub vk: VulkanRenderer,
    pub input: InputManager,
    pub xdg: XdgManager,
    pub layers: LayerManager,
    pub tiling: TilingManager,
    pub visual_cfg: VisualConfig,
    pub new_output: wl_listener,
}

impl Server {
    pub unsafe fn new() -> Box<Self> {
        unsafe {
            std::env::set_var("GTK_CSD", "0");
            wlr_log_init(wlr_log_importance::WLR_INFO, None);

            let config = Config::load();

            let display = wl_display_create();
            assert!(!display.is_null(), "failed to create wl_display");
            let event_loop = wl_display_get_event_loop(display);

            let backend = wlr_backend_autocreate(event_loop, ptr::null_mut());
            assert!(!backend.is_null(), "failed to create wlr_backend");

            let mut vk = VulkanRenderer::new(backend, display);
            let allocator = wlr_allocator_autocreate(backend, vk.wlr_renderer);
            assert!(!allocator.is_null(), "failed to create allocator");
            vk.allocator = allocator;

            let output_layout = wlr_output_layout_create(display);
            let input = InputManager::new(display, output_layout, config.keybinds.clone());
            let xdg = XdgManager::new(display, vk.wlr_renderer, input.seat);
            let layers = LayerManager::new(display, input.seat, output_layout);

            let visual_cfg = VisualConfig {
                border_width: config.border_width,
                corner_radius: config.fx.corner_radius,
                active_border_color: config.active_border,
                inactive_border_color: config.inactive_border,
            };
            let tiling = TilingManager::new(config.gaps, config.border_width);

            let mut server = Box::new(Self {
                config,
                display,
                backend,
                allocator,
                output_layout,
                vk,
                input,
                xdg,
                layers,
                tiling,
                visual_cfg,
                new_output: init_listener(handle_new_output),
            });

            server.input.tiling_ptr = &mut server.tiling;
            server.input.toplevels_ptr = &mut server.xdg.toplevels;
            server.input.attach(backend);
            server.xdg.attach();
            server.layers.attach();
            wl_signal_add(&mut (*backend).events.new_output, &mut server.new_output);

            let socket = wl_display_add_socket_auto(display);
            assert!(!socket.is_null(), "failed to create wayland socket");
            let socket_str = CStr::from_ptr(socket).to_str().unwrap();
            std::env::set_var("WAYLAND_DISPLAY", socket_str);
            println!("WAYLAND_DISPLAY={}", socket_str);

            server
        }
    }

    pub unsafe fn run(&self) {
        unsafe {
            if !wlr_backend_start(self.backend) {
                wl_display_destroy(self.display);
                panic!("failed to start backend");
            }

            if std::env::var_os("UWSM_FINALIZE_VARNAMES").is_some() {
                let _ = std::process::Command::new("uwsm")
                    .args(["finalize", "WAYLAND_DISPLAY"])
                    .spawn();
            } else {
                let _ = std::process::Command::new("dbus-update-activation-environment")
                    .args(["--systemd", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP"])
                    .spawn();
            }

            for cmd in &self.config.exec_once {
                let _ = std::process::Command::new("/bin/sh")
                    .arg("-c")
                    .arg(cmd)
                    .spawn();
            }

            wl_display_run(self.display);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        unsafe {
            wl_display_destroy_clients(self.display);
            wl_display_destroy(self.display);
        }
    }
}
