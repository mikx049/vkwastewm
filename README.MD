# vkwastewm

A tiling Wayland compositor written from scratch in Rust on raw `wlr-sys` bindings, featuring a custom Vulkan renderer with Dual Kawase blur (`org_kde_kwin_blur_manager`) and Lua configuration.

> **Status: `0.1.0` (Early MVP)** — Single workspace tiling, focus, window borders, rounded corners, KWin blur protocol, and Lua keybindings work. Multiple workspaces, XWayland, and screencopy are planned for future releases.

## Features

- **Custom Vulkan Renderer** — Built directly on Vulkan (no GLES fallback), featuring rounded corners and Dual Kawase background blur.
- **KWin Blur Protocol** — Implements `org_kde_kwin_blur_manager` so Wayland/Qt/KDE apps can request native background blur.
- **Raw `wlr-sys` Architecture** — Lightweight Rust core built directly over `wlroots` C ABI without heavy framework boilerplate.
- **Lua Configuration** — Auto-generates `~/.config/vkwaste/init.lua` on first launch with LuaLS type stubs.
- **UWSM Native** — Designed specifically to run under `uwsm` (Universal Wayland Session Manager) and `systemd --user`.

## Dependencies

### Build & Runtime
- `rust` / `cargo`
- `wlroots` (0.18+)
- `vulkan-loader` & `vulkan-headers` (plus `shaderc` / `glslc` if compiling shaders)
- `wayland` & `wayland-protocols`
- `lua` (5.4 or LuaJIT)
- `libinput`, `libxkbcommon`, `pixman`, `seatd` / `elogind`
- `uwsm` (required session manager)

### Optional (Default Config)
- `kitty` (default terminal)
- `fuzzel` (default application launcher)

## Installation

### Clone via HTTPS
```bash
git clone https://github.com/mikx049/vkwastewm.git
```

### Or Clone via SSH
```bash
git clone git@github.com:mikx049/vkwastewm.git
```

### Build & Install
```bash
cd vkwastewm
make build
sudo make install
```

This installs:
- Binary to `/usr/bin/vkwastewm`
- UWSM session entry to `/usr/share/wayland-sessions/vkwastewm.desktop`
- License to `/usr/share/licenses/vkwastewm/LICENSE`

## Usage

### Via Display Manager (SDDM / GDM)
Select **vkwastewm** from your session list (launches via `uwsm start -- vkwastewm`).

### From TTY
```bash
uwsm start -- vkwastewm
```

## Configuration

On first launch, `vkwastewm` automatically generates `~/.config/vkwaste/init.lua`:

```lua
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
```

### Default Keybindings

| Keybinding | Action |
| :--- | :--- |
| `Super + Return` | Spawn `kitty` |
| `Super + D` | Spawn `fuzzel` |
| `Super + Q` | Close focused window |
| `Super + M` | Exit compositor |

## License

BSD 3-Clause License — see [LICENSE](LICENSE) for details.
EOF
