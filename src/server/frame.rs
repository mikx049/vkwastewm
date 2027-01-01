use super::output::Output;
use super::Server;
use crate::container_of;
use crate::vulkan::VulkanRenderer;
use std::ffi::c_void;
use std::ptr;
use std::time::{SystemTime, UNIX_EPOCH};
use wlr_sys::{wayland_sys::server::*, *};

struct LayerRender<'a> {
    vk: &'a VulkanRenderer,
    pass: *mut wlr_render_pass,
    x: i32,
    y: i32,
    now: timespec,
    captured_tex: *mut wlr_texture,
}

unsafe extern "C" fn render_layer_iter(
    surface: *mut wlr_surface,
    sx: i32,
    sy: i32,
    data: *mut c_void,
) {
    unsafe {
        let d = &mut *(data as *mut LayerRender);
        let tex = wlr_surface_get_texture(surface);
        if !tex.is_null() {
            d.captured_tex = tex;
        }
        d.vk.draw_texture(d.pass, surface, d.x + sx, d.y + sy, &d.now);
    }
}

unsafe fn render_layers(
    server: *mut Server,
    pass: *mut wlr_render_pass,
    now: timespec,
    targets: &[zwlr_layer_shell_v1_layer],
) -> *mut wlr_texture {
    unsafe {
        let mut bg_tex = ptr::null_mut();
        for &layer in &(*server).layers.layers {
            if targets.contains(&(*(*layer).wlr_layer).current.layer) {
                let mut d = LayerRender {
                    vk: &(*server).vk,
                    pass,
                    x: (*layer).x,
                    y: (*layer).y,
                    now,
                    captured_tex: ptr::null_mut(),
                };
                wlr_layer_surface_v1_for_each_surface(
                    (*layer).wlr_layer,
                    Some(render_layer_iter),
                    &mut d as *mut _ as *mut c_void,
                );
                if !d.captured_tex.is_null() {
                    bg_tex = d.captured_tex;
                }
            }
        }
        bg_tex
    }
}

pub unsafe extern "C" fn handle_output_frame(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let output = container_of!(listener, Output, frame);
        let (wlr_out, server) = ((*output).wlr_output, (*output).server);
        let mut state: wlr_output_state = std::mem::zeroed();
        wlr_output_state_init(&mut state);

        let pass = wlr_output_begin_render_pass(wlr_out, &mut state, ptr::null_mut());
        if pass.is_null() {
            wlr_output_state_finish(&mut state);
            return;
        }

        let (sw, sh) = ((*wlr_out).width, (*wlr_out).height);
        (*server).vk.clear(pass, sw, sh, [0.0, 0.0, 0.0, 1.0]);

        let dur = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let now = timespec {
            tv_sec: dur.as_secs() as i64,
            tv_nsec: dur.subsec_nanos() as i64,
        };
        let bg_tex = render_layers(
            server,
            pass,
            now,
            &[
                zwlr_layer_shell_v1_layer::ZWLR_LAYER_SHELL_V1_LAYER_BACKGROUND,
                zwlr_layer_shell_v1_layer::ZWLR_LAYER_SHELL_V1_LAYER_BOTTOM,
            ],
        );

        let (cx, cy) = ((*(*server).input.cursor).x, (*(*server).input.cursor).y);
        let list = &(*server).xdg.toplevels;
        if let Some(hov) = (*server).tiling.window_at(list, cx, cy) {
            (*server).tiling.focus_window((*server).input.seat, list, hov);
        } else if let Some(&last) = list.last() {
            if !list.contains(&(*server).tiling.focused) {
                (*server).tiling.focus_window((*server).input.seat, list, last);
            }
        } else {
            (*server).tiling.focused = ptr::null_mut();
            wlr_seat_keyboard_clear_focus((*server).input.seat);
        }

        (*server).tiling.relayout(list, sw, sh);
        let cfg = &(*server).visual_cfg;
        let mut temp = Vec::new();

        for &win in list {
            let base = (*(*win).xdg_toplevel).base;
            let surface = (*base).surface;
            let geo = (*base).current.geometry;
            let w = if geo.width > 0 { geo.width } else { (*surface).current.width };
            let h = if geo.height > 0 { geo.height } else { (*surface).current.height };

            if w > 0 && h > 0 {
                let rect = [
                    ((*win).x + geo.x) as f32,
                    ((*win).y + geo.y) as f32,
                    w as f32,
                    h as f32,
                ];
                if (*server).xdg.blur.is_blurred(surface) && !bg_tex.is_null() {
                    if let Some(r) = (*server).vk.draw_blurred_bg(
                        pass,
                        bg_tex,
                        rect,
                        [sw as f32, sh as f32],
                        cfg.corner_radius as f32,
                        45.0,
                    ) {
                        temp.push(r);
                    }
                }
                let color = if win == (*server).tiling.focused {
                    cfg.active_border_color
                } else {
                    cfg.inactive_border_color
                };
                if let Some(r) = (*server).vk.draw_rounded_window(
                    pass,
                    surface,
                    rect,
                    cfg.corner_radius as f32,
                    cfg.border_width as f32,
                    color,
                    &now,
                ) {
                    temp.push(r);
                }
            }
        }

        render_layers(
            server,
            pass,
            now,
            &[
                zwlr_layer_shell_v1_layer::ZWLR_LAYER_SHELL_V1_LAYER_TOP,
                zwlr_layer_shell_v1_layer::ZWLR_LAYER_SHELL_V1_LAYER_OVERLAY,
            ],
        );
        wlr_output_add_software_cursors_to_render_pass(wlr_out, pass, ptr::null());
        wlr_render_pass_submit(pass);
        wlr_output_commit_state(wlr_out, &state);
        wlr_output_state_finish(&mut state);

        for (tex, buf) in temp {
            wlr_texture_destroy(tex);
            wlr_buffer_drop(buf);
        }
    }
}
