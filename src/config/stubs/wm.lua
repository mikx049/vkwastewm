---@meta

---@class WmFxConfig
---@field corner_radius? integer Promień zaokrąglenia rogów okien i obramówki (wymaga SSD)
---@field blur_strength? number Siła rozmycia tła pod oknami (np. 18.0)

---@class WmConfig
---@field gaps? integer Odstępy (gaps) między oknami i krawędzią ekranu w pikselach
---@field border_width? integer Grubość obramówki okien w pikselach
---@field active_border? string Kolor HEX aktywnego okna (np. "#00ffff")
---@field inactive_border? string Kolor HEX nieaktywnego okna (np. "#2e3440")
---@field fx? WmFxConfig Efekty wizualne okien

---@alias WmMod "Super" | "Shift" | "Ctrl" | "Alt"
---@alias WmAction "close" | "exit" | { spawn: string }

---@class wm
wm = {}

---@param opts WmConfig
function wm.setup(opts) end

---@param mods WmMod[]
---@param key string
---@param action WmAction
function wm.bind(mods, key, action) end

---@param cmd string
function wm.exec_once(cmd) end
