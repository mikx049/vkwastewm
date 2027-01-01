use super::InputManager;
use crate::config::Action;
use crate::container_of;
use crate::server::init_listener;
use std::ffi::{c_void, CString};
use std::ptr;
use wlr_sys::{wayland_sys::server::*, *};
use xkbcommon_sys::*;

#[repr(C)]
pub struct Keyboard {
    pub wlr_keyboard: *mut wlr_keyboard,
    pub manager: *mut InputManager,
    pub key: wl_listener,
    pub modifiers: wl_listener,
    pub destroy: wl_listener,
}

pub unsafe fn attach(manager: *mut InputManager, device: *mut wlr_input_device) {
    unsafe {
        let wlr_kb = wlr_keyboard_from_input_device(device);
        let context = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
        let keymap = xkb_keymap_new_from_names(context, ptr::null(), XKB_KEYMAP_COMPILE_NO_FLAGS);

        wlr_keyboard_set_keymap(wlr_kb, keymap as *mut _);
        xkb_keymap_unref(keymap);
        xkb_context_unref(context);
        wlr_keyboard_set_repeat_info(wlr_kb, 25, 600);

        let kb = Box::into_raw(Box::new(Keyboard {
            wlr_keyboard: wlr_kb,
            manager,
            key: init_listener(handle_key),
            modifiers: init_listener(handle_modifiers),
            destroy: init_listener(handle_destroy),
        }));

        wl_signal_add(&mut (*wlr_kb).events.key, &mut (*kb).key);
        wl_signal_add(&mut (*wlr_kb).events.modifiers, &mut (*kb).modifiers);
        wl_signal_add(&mut (*device).events.destroy, &mut (*kb).destroy);
        wlr_seat_set_keyboard((*manager).seat, wlr_kb);
    }
}

fn mods_to_mask(mods: &[String]) -> u32 {
    let mut mask = 0;
    for m in mods {
        match m.as_str() {
            "Super" | "Logo" => mask |= wlr_keyboard_modifier::WLR_MODIFIER_LOGO.0,
            "Shift" => mask |= wlr_keyboard_modifier::WLR_MODIFIER_SHIFT.0,
            "Ctrl" | "Control" => mask |= wlr_keyboard_modifier::WLR_MODIFIER_CTRL.0,
            "Alt" => mask |= wlr_keyboard_modifier::WLR_MODIFIER_ALT.0,
            _ => {}
        }
    }
    mask
}

unsafe extern "C" fn handle_key(listener: *mut wl_listener, data: *mut c_void) {
    unsafe {
        let kb = container_of!(listener, Keyboard, key);
        let mgr = (*kb).manager;
        let event = &*(data as *const wlr_keyboard_key_event);

        let mut syms: *const xkb_keysym_t = ptr::null();
        let nsyms = xkb_state_key_get_syms((*(*kb).wlr_keyboard).xkb_state, event.keycode + 8, &mut syms);
        let active_mods = wlr_keyboard_get_modifiers((*kb).wlr_keyboard);
        let mut handled = false;

        if event.state == wl_keyboard_key_state::WL_KEYBOARD_KEY_STATE_PRESSED {
            for i in 0..nsyms {
                let sym = *syms.add(i as usize);
                for bind in &(*mgr).keybinds {
                    if active_mods != mods_to_mask(&bind.mods) {
                        continue;
                    }
                    let Ok(c_key) = CString::new(bind.key.as_str()) else { continue };
                    let target = xkb_keysym_from_name(c_key.as_ptr(), XKB_KEYSYM_CASE_INSENSITIVE);
                    if target != XKB_KEY_NoSymbol && sym == target {
                        match &bind.action {
                            Action::Spawn(cmd) => {
                                let _ = std::process::Command::new("/bin/sh").arg("-c").arg(cmd).spawn();
                            }
                            Action::CloseWindow => {
                                if !(*mgr).tiling_ptr.is_null() {
                                    let focused = (*(*mgr).tiling_ptr).focused;
                                    if !focused.is_null() {
                                        wlr_xdg_toplevel_send_close((*focused).xdg_toplevel);
                                    }
                                }
                            }
                            Action::Exit => {
                                let _ = std::process::Command::new("uwsm").arg("stop").spawn();
                                wl_display_terminate((*mgr).display);
                            }
                        }
                        handled = true;
                        break;
                    }
                }
            }
        }

        if !handled {
            wlr_seat_set_keyboard((*mgr).seat, (*kb).wlr_keyboard);
            wlr_seat_keyboard_notify_key((*mgr).seat, event.time_msec, event.keycode, event.state.0);
        }
    }
}

unsafe extern "C" fn handle_modifiers(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let kb = container_of!(listener, Keyboard, modifiers);
        let mgr = (*kb).manager;
        wlr_seat_set_keyboard((*mgr).seat, (*kb).wlr_keyboard);
        wlr_seat_keyboard_notify_modifiers((*mgr).seat, &(*(*kb).wlr_keyboard).modifiers);
    }
}

unsafe extern "C" fn handle_destroy(listener: *mut wl_listener, _data: *mut c_void) {
    unsafe {
        let kb = container_of!(listener, Keyboard, destroy);
        wl_list_remove(&mut (*kb).key.link);
        wl_list_remove(&mut (*kb).modifiers.link);
        wl_list_remove(&mut (*kb).destroy.link);
        drop(Box::from_raw(kb));
    }
}
