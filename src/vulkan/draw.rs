use super::barrier::run_quad_pass;
use super::blur_pipeline::{DownPushConstants, UpPushConstants};
use super::pipeline::WindowPushConstants;
use super::VulkanRenderer;
use wlr_sys::*;

impl VulkanRenderer {
    pub unsafe fn clear(&self, pass: *mut wlr_render_pass, w: i32, h: i32, color: [f32; 4]) {
        unsafe { self.draw_rect(pass, 0, 0, w, h, color) }
    }

    pub unsafe fn draw_rect(&self, pass: *mut wlr_render_pass, x: i32, y: i32, width: i32, height: i32, color: [f32; 4]) {
        unsafe {
            let mut opts: wlr_render_rect_options = std::mem::zeroed();
            opts.box_ = wlr_box { x, y, width, height };
            opts.color = wlr_render_color { r: color[0], g: color[1], b: color[2], a: color[3] };
            wlr_render_pass_add_rect(pass, &opts);
        }
    }

    pub unsafe fn draw_texture(&self, pass: *mut wlr_render_pass, surface: *mut wlr_surface, x: i32, y: i32, now: &timespec) {
        unsafe {
            let texture = wlr_surface_get_texture(surface);
            if texture.is_null() {
                return;
            }
            let mut opts: wlr_render_texture_options = std::mem::zeroed();
            opts.texture = texture;
            opts.src_box = wlr_fbox { x: 0.0, y: 0.0, width: (*surface).current.width as f64, height: (*surface).current.height as f64 };
            opts.dst_box = wlr_box { x, y, width: (*surface).current.width, height: (*surface).current.height };
            wlr_render_pass_add_texture(pass, &opts);
            wlr_surface_send_frame_done(surface, now);
        }
    }

    pub unsafe fn draw_blurred_bg(&self, pass: *mut wlr_render_pass, bg_tex: *mut wlr_texture, rect: [f32; 4], screen: [f32; 2], radius: f32, strength: f32) -> Option<(*mut wlr_texture, *mut wlr_buffer)> {
        unsafe {
            let (out_w, out_h) = (rect[2] as i32, rect[3] as i32);
            let (down_w, down_h) = ((out_w / 2).max(1), (out_h / 2).max(1));
            let offset = (strength / 6.0).max(1.0);

            let down_pc = DownPushConstants {
                uv_rect: [rect[0] / screen[0], rect[1] / screen[1], rect[2] / screen[0], rect[3] / screen[1]],
                halfpixel: [0.5 / down_w as f32, 0.5 / down_h as f32],
                offset,
                _pad: 0.0,
            };
            let (down_tex, down_buf) = run_quad_pass(self, bg_tex, down_w, down_h, self.blur_pipeline.down_pipe, self.blur_pipeline.down_layout, self.blur_pipeline.down_sampler, &down_pc)?;

            let up_pc = UpPushConstants {
                size: [rect[2], rect[3]],
                halfpixel: [0.5 / out_w as f32, 0.5 / out_h as f32],
                offset,
                radius,
                _pad: [0.0, 0.0],
            };
            let up_res = run_quad_pass(self, down_tex, out_w, out_h, self.blur_pipeline.up_pipe, self.blur_pipeline.up_layout, self.blur_pipeline.up_sampler, &up_pc);

            wlr_texture_destroy(down_tex);
            wlr_buffer_drop(down_buf);

            let (dst_tex, buf) = up_res?;
            let mut opts: wlr_render_texture_options = std::mem::zeroed();
            opts.texture = dst_tex;
            opts.src_box = wlr_fbox { x: 0.0, y: 0.0, width: out_w as f64, height: out_h as f64 };
            opts.dst_box = wlr_box { x: rect[0] as i32, y: rect[1] as i32, width: out_w, height: out_h };
            wlr_render_pass_add_texture(pass, &opts);
            Some((dst_tex, buf))
        }
    }

    pub unsafe fn draw_rounded_window(&self, pass: *mut wlr_render_pass, surface: *mut wlr_surface, rect: [f32; 4], radius: f32, border_width: f32, border_color: [f32; 4], now: &timespec) -> Option<(*mut wlr_texture, *mut wlr_buffer)> {
        unsafe {
            let bw = border_width as i32;
            let (out_w, out_h) = (rect[2] as i32 + bw * 2, rect[3] as i32 + bw * 2);
            let pc = WindowPushConstants { rect: [border_width, border_width, rect[2], rect[3]], screen: [out_w as f32, out_h as f32], radius, border_width, border_color };
            let (dst_tex, buf) = run_quad_pass(self, wlr_surface_get_texture(surface), out_w, out_h, self.win_pipeline.pipeline, self.win_pipeline.layout, self.win_pipeline.sampler, &pc)?;

            let mut opts: wlr_render_texture_options = std::mem::zeroed();
            opts.texture = dst_tex;
            opts.src_box = wlr_fbox { x: 0.0, y: 0.0, width: out_w as f64, height: out_h as f64 };
            opts.dst_box = wlr_box { x: rect[0] as i32 - bw, y: rect[1] as i32 - bw, width: out_w, height: out_h };
            wlr_render_pass_add_texture(pass, &opts);
            wlr_surface_send_frame_done(surface, now);
            Some((dst_tex, buf))
        }
    }
}
