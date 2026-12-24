-- Knopf, Hebel, Druckplatte: an oder aus
local P = require("skald/parts")
local who = require("skald/who")
local Switch = {
    keys = {
        by = "use", on = false, text = "Use", hold = 0, once = false, reach = 0.7, press = v3(0, -0.05, 0), tilt = 0,
        glow = P.may("list"), sends = "", sound = "",
    },
}
local BY = { use = true, weight = true, shot = true }

function Switch.new(e, o, p)
    if not BY[o.by] then error(`{p.where}.by is '{o.by}', use "use", "weight" or "shot"`, 0) end
    if o.by == "use" then
        P.add(e, "use", { text = o.text, run = function(by) p:set(not p.on or o.hold > 0, by) end })
    end
    if o.glow then e.glow = o.glow[if o.on then 2 else 1] end
    return { on = o.on, k = if o.on then 1 else 0, t = 0 }
end
function Switch:set(on, by)
    if on then self.t = 0 end
    if on == self.on or self.o.once and self.on then return end
    self.on = on
    local e, o = self.e, self.o
    if o.sound ~= "" then audio:play(o.sound, { pos = e.pos }) end
    local ev = { who = e, on = on, by = by, name = e.name }
    emit("switched", ev)
    if o.sends ~= "" then emit(o.sends, ev) end
end
-- skald/health meldet Treffer hierher
function Switch:shot(by)
    if self.o.by == "shot" then self:set(not self.on or self.o.hold > 0, by) end
end
function Switch:weighed()
    for _, e in world:near(self.home, self.o.reach + 1.5) do
        if e == self.e or math.abs(e.pos.y - self.home.y) > 1 then continue end
        if dist(e.pos, self.home) < self.o.reach + e.radius * 0.5 then return e end
    end
    return nil
end
function Switch:tick(dt)
    local o, e = self.o, self.e
    self.t += dt
    if o.by == "weight" then
        local by = self:weighed()
        if by then self:set(true, by) elseif self.t > math.max(o.hold, 0.12) then self:set(false) end
    elseif self.on and o.hold > 0 and self.t > o.hold then
        self:set(false)
    end
    local want = if self.on then 1 else 0
    if self.k == want then return end
    self.k += clamp(want - self.k, -dt / 0.14, dt / 0.14)
    self:place()
end
function Switch:place()
    if not self.e.alive then return end
    local o, e, k = self.o, self.e, smooth(self.k)
    if o.tilt ~= 0 then e:rotate(self.yaw, o.tilt * k, 0) else e.pos = self.home + o.press * k end
    if o.glow then e.glow = lerp(o.glow[1], o.glow[2], k) end
end
function Switch:state() return { on = self.on } end
function Switch:restore(s)
    self.on, self.k = s.on, if s.on then 1 else 0
    self:place()
end
return Switch
