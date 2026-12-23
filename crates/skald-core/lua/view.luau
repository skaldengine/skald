-- Kameras: Ich, Verfolger, Schulter, von oben, von der Seite, über allem, rundherum.
--   local v = require("skald/view").new("top", hero, { dist = 16 })
--   function tick(dt) v:tick(dt, input) end
local B = require("skald/view/base")
local V = {}
local FILES = {
    first = "first", third = "third", shoulder = "third", top = "top", side = "side", over = "over", orbit = "orbit",
}
local kinds = {}

local function kind(name)
    if kinds[name] then return kinds[name] end
    local file = FILES[name]
    if not file then error(`there is no view '{name}', use first, third, shoulder, top, side, over or orbit`, 3) end
    local all = require("skald/view/" .. file)
    local k = table.clone(all)
    k.keys = table.clone(all.keys)
    for key, v in all.more and all.more[name] or {} do
        k.keys[key] = v
    end
    k.name, k.__index = name, k
    setmetatable(k, B)
    kinds[name] = k
    return k
end

-- e: Figur, eine Liste davon oder nil. o.cam: Kamera, ohne Angabe die erste, false = rechnet nur
function V.new(name, e, o)
    local k = kind(name)
    local own = o and o.cam
    o = B.options(k, o)
    local v = setmetatable({ target = e, o = o, kind = name, kick_up = 0, kick_side = 0 }, k)
    v.cam = if own == nil then cam else own
    v.yaw, v.pitch, v.dist, v.fov = o.yaw or 0, o.pitch or 0, o.dist or 0, o.fov
    if k.start then v:start() end
    return v
end

return V
