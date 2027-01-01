use crate::xdg::toplevel::Toplevel;
use wlr_sys::*;

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct TilingManager {
    pub gap: i32,
    pub border: i32,
    pub focused: *mut Toplevel,
    pub history: Vec<(*mut Toplevel, *mut Toplevel)>,
}

impl TilingManager {
    pub fn new(gap: i32, border: i32) -> Self {
        Self {
            gap,
            border,
            focused: std::ptr::null_mut(),
            history: Vec::new(),
        }
    }

    pub unsafe fn window_at(
        &self,
        toplevels: &[*mut Toplevel],
        cx: f64,
        cy: f64,
    ) -> Option<*mut Toplevel> {
        unsafe {
            let ix = cx as i32;
            let iy = cy as i32;
            for &win in toplevels.iter().rev() {
                let surface = (*(*(*win).xdg_toplevel).base).surface;
                let w = (*surface).current.width;
                let h = (*surface).current.height;
                if ix >= (*win).x && ix < (*win).x + w && iy >= (*win).y && iy < (*win).y + h {
                    return Some(win);
                }
            }
            None
        }
    }

    pub unsafe fn focus_window(
        &mut self,
        seat: *mut wlr_seat,
        toplevels: &[*mut Toplevel],
        win: *mut Toplevel,
    ) {
        unsafe {
            if !self.focused.is_null() && !toplevels.contains(&self.focused) {
                self.focused = std::ptr::null_mut();
            }

            if win.is_null() || self.focused == win {
                return;
            }

            if !self.focused.is_null() {
                wlr_xdg_toplevel_set_activated((*self.focused).xdg_toplevel, false);
            }

            self.focused = win;
            wlr_xdg_toplevel_set_activated((*win).xdg_toplevel, true);

            let surface = (*(*(*win).xdg_toplevel).base).surface;
            let keyboard = wlr_seat_get_keyboard(seat);
            if !keyboard.is_null() {
                wlr_seat_keyboard_notify_enter(
                    seat,
                    surface,
                    (*keyboard).keycodes.as_ptr(),
                    (*keyboard).num_keycodes,
                    &(*keyboard).modifiers,
                );
            }
        }
    }

    pub unsafe fn relayout(
        &mut self,
        toplevels: &[*mut Toplevel],
        screen_w: i32,
        screen_h: i32,
    ) {
        unsafe {
            self.history.retain(|&(win, _)| toplevels.contains(&win));
            if !self.focused.is_null() && !toplevels.contains(&self.focused) {
                self.focused = std::ptr::null_mut();
            }

            if toplevels.is_empty() {
                return;
            }

            for &win in toplevels {
                if !self.history.iter().any(|&(w, _)| w == win) {
                    let parent = if !self.focused.is_null()
                        && self.focused != win
                        && toplevels.contains(&self.focused)
                    {
                        self.focused
                    } else {
                        std::ptr::null_mut()
                    };
                    self.history.push((win, parent));
                }
            }

            let step = self.gap + self.border;
            let inner_gap = self.gap + self.border * 2;

            let mut rects: Vec<Rect> = vec![
                Rect {
                    x: step,
                    y: step,
                    w: (screen_w - step * 2).max(1),
                    h: (screen_h - step * 2).max(1),
                };
                toplevels.len()
            ];

            for i in 1..toplevels.len() {
                let win = toplevels[i];
                let parent_ptr = self
                    .history
                    .iter()
                    .find(|&&(w, _)| w == win)
                    .map(|&(_, p)| p)
                    .unwrap_or(std::ptr::null_mut());

                let target_idx = toplevels[..i]
                    .iter()
                    .position(|&w| w == parent_ptr)
                    .unwrap_or(i - 1);

                let r = rects[target_idx];

                if r.w >= r.h {
                    let half_w = (r.w - inner_gap) / 2;
                    let right_w = r.w - half_w - inner_gap;
                    rects[target_idx] = Rect {
                        x: r.x,
                        y: r.y,
                        w: half_w.max(1),
                        h: r.h,
                    };
                    rects[i] = Rect {
                        x: r.x + half_w + inner_gap,
                        y: r.y,
                        w: right_w.max(1),
                        h: r.h,
                    };
                } else {
                    let half_h = (r.h - inner_gap) / 2;
                    let bottom_h = r.h - half_h - inner_gap;
                    rects[target_idx] = Rect {
                        x: r.x,
                        y: r.y,
                        w: r.w,
                        h: half_h.max(1),
                    };
                    rects[i] = Rect {
                        x: r.x,
                        y: r.y + half_h + inner_gap,
                        w: r.w,
                        h: bottom_h.max(1),
                    };
                }
            }

            for (i, &win) in toplevels.iter().enumerate() {
                let r = rects[i];
                (*win).x = r.x;
                (*win).y = r.y;

                let surface = (*(*(*win).xdg_toplevel).base).surface;
                if (*surface).current.width != r.w || (*surface).current.height != r.h {
                    wlr_xdg_toplevel_set_size((*win).xdg_toplevel, r.w, r.h);
                }
            }
        }
    }
}

