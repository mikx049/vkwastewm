use mlua::prelude::*;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Action {
    Spawn(String),
    CloseWindow,
    Exit,
}

#[derive(Clone, Debug)]
pub struct Keybind {
    pub mods: Vec<String>,
    pub key: String,
    pub action: Action,
}

#[derive(Clone, Debug)]
pub struct FxConfig {
    pub corner_radius: i32,
    pub blur_strength: f32,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub gaps: i32,
    pub border_width: i32,
    pub active_border: [f32; 4],
    pub inactive_border: [f32; 4],
    pub fx: FxConfig,
    pub keybinds: Vec<Keybind>,
    pub exec_once: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            gaps: 4,
            border_width: 2,
            active_border: [0.0, 1.0, 1.0, 1.0],
            inactive_border: [0.18, 0.2, 0.24, 1.0],
            fx: FxConfig {
                corner_radius: 10,
                blur_strength: 18.0,
            },
            keybinds: vec![
                Keybind {
                    mods: vec!["Super".into()],
                    key: "Return".into(),
                    action: Action::Spawn("ghostty".into()),
                },
                Keybind {
                    mods: vec!["Super".into()],
                    key: "q".into(),
                    action: Action::CloseWindow,
                },
                Keybind {
                    mods: vec!["Super".into()],
                    key: "m".into(),
                    action: Action::Exit,
                },
            ],
            exec_once: Vec::new(),
        }
    }
}

pub fn parse_hex_color(hex: &str) -> [f32; 4] {
    let hex = hex.trim_start_matches('#');
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
        let a = if hex.len() == 8 {
            u8::from_str_radix(&hex[6..8], 16).unwrap_or(255) as f32 / 255.0
        } else {
            1.0
        };
        [r, g, b, a]
    } else {
        [0.0, 1.0, 1.0, 1.0]
    }
}

impl Config {
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let config_dir = Self::config_dir();
        let stubs_dir = config_dir.join("stubs");
        let init_file = config_dir.join("init.lua");

        let _ = fs::create_dir_all(&stubs_dir);
        let _ = fs::write(stubs_dir.join("wm.lua"), include_str!("stubs/wm.lua"));

        if !init_file.exists() {
            let _ = fs::write(&init_file, DEFAULT_INIT_LUA);
        }

        let Ok(script) = fs::read_to_string(&init_file) else {
            return cfg;
        };

        let lua = Lua::new();
        let cfg_rc = Rc::new(RefCell::new(cfg.clone()));
        cfg_rc.borrow_mut().keybinds.clear();

        let result: LuaResult<()> = lua.scope(|scope| {
            let wm = lua.create_table()?;

            let c_setup = Rc::clone(&cfg_rc);
            let setup_fn = scope.create_function(move |_, opts: LuaTable| {
                let mut c = c_setup.borrow_mut();
                if let Ok(gaps) = opts.get::<i32>("gaps") {
                    c.gaps = gaps;
                }
                if let Ok(bw) = opts.get::<i32>("border_width") {
                    c.border_width = bw;
                }
                if let Ok(active) = opts.get::<String>("active_border") {
                    c.active_border = parse_hex_color(&active);
                }
                if let Ok(inactive) = opts.get::<String>("inactive_border") {
                    c.inactive_border = parse_hex_color(&inactive);
                }
                if let Ok(fx_tbl) = opts.get::<LuaTable>("fx") {
                    if let Ok(cr) = fx_tbl.get::<i32>("corner_radius") {
                        c.fx.corner_radius = cr.max(0);
                    }
                    if let Ok(bs) = fx_tbl.get::<f32>("blur_strength") {
                        c.fx.blur_strength = bs.max(0.0);
                    }
                }
                Ok(())
            })?;

            let c_bind = Rc::clone(&cfg_rc);
            let bind_fn: LuaFunction = scope.create_function(
                move |_, (mods, key, act): (Vec<String>, String, LuaValue)| {
                    let action = match act {
                        LuaValue::String(s) => match s.to_str()?.as_ref() {
                            "close" => Action::CloseWindow,
                            "exit" => Action::Exit,
                            cmd => Action::Spawn(cmd.to_string()),
                        },
                        LuaValue::Table(t) => {
                            if let Ok(cmd) = t.get::<String>("spawn") {
                                Action::Spawn(cmd)
                            } else {
                                return Err(LuaError::RuntimeError("Unknown action table".into()));
                            }
                        }
                        _ => return Err(LuaError::RuntimeError("Invalid bind action".into())),
                    };

                    c_bind.borrow_mut().keybinds.push(Keybind { mods, key, action });
                    Ok(())
                },
            )?;

            let c_exec = Rc::clone(&cfg_rc);
            let exec_fn = scope.create_function(move |_, cmd: String| {
                c_exec.borrow_mut().exec_once.push(cmd);
                Ok(())
            })?;

            wm.set("setup", setup_fn)?;
            wm.set("bind", bind_fn)?;
            wm.set("exec_once", exec_fn)?;
            lua.globals().set("wm", wm)?;

            lua.load(&script).set_name("init.lua").exec()?;
            Ok(())
        });

        match result {
            Ok(()) => {
                println!("Loaded Lua config from {}", init_file.display());
                cfg = cfg_rc.borrow().clone();
            }
            Err(err) => {
                eprintln!("Lua config error: {}", err);
            }
        }

        cfg
    }

    pub fn config_dir() -> PathBuf {
        let base = std::env::var("XDG_CONFIG_HOME")
            .unwrap_or_else(|_| format!("{}/.vkwaste", std::env::var("HOME").unwrap_or_default()));
        PathBuf::from(base).join("vkwaste")
    }
}

const DEFAULT_INIT_LUA: &str = r##"---@meta stubs/wm.lua

wm.setup({
    gaps = 4,
    border_width = 2,
    active_border = "#00ffff",
    inactive_border = "#2e3440",
    fx = {
        corner_radius = 10,
        blur_strength = 18.0,
    },
})

wm.bind({ "Super" }, "Return", { spawn = "kitty" })
wm.bind({ "Super" }, "d", { spawn = "fuzzel" })
wm.bind({ "Super" }, "q", "close")
wm.bind({ "Super" }, "m", "exit")
"##;
