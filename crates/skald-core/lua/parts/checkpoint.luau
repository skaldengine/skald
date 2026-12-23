-- Hier geht es nach dem Tod weiter
local P = require("skald/parts")
local who = require("skald/who")
local Point = {
    keys = { radius = 2, glow = P.may("list"), offset = v3(), sound = "", save = false, order = 0 },
}
function Point.new(e, o)
    if o.glow then e.glow = o.glow[1] end
    return { on = false, k = 0 }
end
function Point:tick(dt)
    local e, o = self.e, self.o
    for _, p in who.all() do
        if p.dead or p.point == self or not who.touches(p.e, self.home, o.radius) then continue end
        -- Zurücklaufen setzt keinen früheren Punkt
        if p.point and o.order > 0 and p.point.o.order > o.order then continue end
        p.point = self
        require("skald/spawn").home(p.e, self.home + o.offset, self.yaw)
        if o.sound ~= "" then audio:play(o.sound, { pos = self.home }) end
        if o.save then require("skald/save").checkpoint(e.name) end
        emit("checkpoint", { who = e, by = p.e, name = e.name })
        if not e.alive then return end
    end
    local on = false
    for _, p in who.all() do
        on = on or p.point == self
    end
    self.on = on
    if o.glow then
        self.k = damp(self.k, if on then 1 else 0, 5, dt)
        e.glow = lerp(o.glow[1], o.glow[2], self.k)
    end
end
function Point:state() return { on = self.on } end
function Point:restore(s)
    if not s.on then return end
    for _, p in who.all() do
        p.point = self
        require("skald/spawn").home(p.e, self.home + self.o.offset, self.yaw)
    end
end
return Point
