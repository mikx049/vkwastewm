use crate::vulkan::VulkanRenderer;
use wlr_sys::*;

pub struct VisualConfig {
    pub border_width: i32,
    pub corner_radius: i32,
    pub active_border_color: [f32; 4],
    pub inactive_border_color: [f32; 4],
}

impl Default for VisualConfig {
    fn default() -> Self {
        Self {
            border_width: 2,
            corner_radius: 0,
            active_border_color: [0.0, 1.0, 1.0, 1.0],
            inactive_border_color: [0.18, 0.2, 0.24, 1.0],
        }
    }
}

pub unsafe fn draw_window_border(
    vk: &VulkanRenderer,
    pass: *mut wlr_render_pass,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    is_active: bool,
    config: &VisualConfig,
) {
    unsafe {
        if width <= 0 || height <= 0 || config.border_width <= 0 {
            return;
        }

        let t = config.border_width;
        let r = config.corner_radius.min(width / 2).min(height / 2);
        let color = if is_active {
            config.active_border_color
        } else {
            config.inactive_border_color
        };

        vk.draw_rect(pass, x + r, y - t, width - r * 2, t, color);
        vk.draw_rect(pass, x + r, y + height, width - r * 2, t, color);
        vk.draw_rect(pass, x - t, y + r, t, height - r * 2, color);
        vk.draw_rect(pass, x + width, y + r, t, height - r * 2, color);

        if r > 0 {
            let outer_r = (r + t) as f32;
            let inner_r = r as f32;

            for dy in -t..r {
                for dx in -t..r {
                    let dist_x = (r - dx) as f32 - 0.5;
                    let dist_y = (r - dy) as f32 - 0.5;
                    let dist = (dist_x * dist_x + dist_y * dist_y).sqrt();

                    if dist <= outer_r && dist >= inner_r {
                        let alpha_out = (outer_r - dist).clamp(0.0, 1.0);
                        let alpha_in = (dist - inner_r).clamp(0.0, 1.0);
                        let alpha = alpha_out * alpha_in;

                        if alpha > 0.05 {
                            let c = [color[0], color[1], color[2], color[3] * alpha];
                            vk.draw_rect(pass, x + dx, y + dy, 1, 1, c);
                            vk.draw_rect(pass, x + width - 1 - dx, y + dy, 1, 1, c);
                            vk.draw_rect(pass, x + dx, y + height - 1 - dy, 1, 1, c);
                            vk.draw_rect(pass, x + width - 1 - dx, y + height - 1 - dy, 1, 1, c);
                        }
                    }
                }
            }
        }
    }
}
