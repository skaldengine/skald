-- Tut weh: Stacheln, Lava, Säge, Feuer
local P = require("skald/parts")
local who = require("skald/who")
local Hurt = {
    keys = {
        amount = 10, steady = false, size = v3(0.5, 0.5, 0.5), radius = 0, who = "any", push = 0, needs = {},
        any = false, beat = P.may("list"), move = v3(), offset = v3(), kind = "trap", sound = "",
    },
}
function Hurt.new(e, o, p)
    if o.beat and #o.beat < 2 then error(`{p.where}.beat needs [seconds on, seconds off, start]`, 0) end
    return { t = o.beat and o.beat[3] or 0, on = true, k = 1, hot = {} }
end
function Hurt:tick(dt)
    local e, o = self.e, self.o
    self.t += dt
    local was = self.on
    self.on = P.ready(self)
    if o.beat then self.on = self.on and self.t % (o.beat[1] + o.beat[2]) < o.beat[1] end
    if self.on and not was and o.sound ~= "" then audio:play(o.sound, { pos = self.home }) end
    if vector.magnitude(o.move) > 0 then
        self.k = clamp(self.k + (if self.on then dt / 0.09 else -dt / 0.35), 0, 1)
        e.pos = self.home + o.move * (1 - smooth(self.k))
    end
    for t, left in self.hot do
        self.hot[t] = if left > dt then left - dt else nil
    end
    if not self.on then return end
    local health = require("skald/health")
    local at = self.home + o.offset
    if vector.magnitude(o.move) == 0 then at = e.pos + o.offset end
    for _, t in who.within(o.who, at, if o.radius > 0 then o.radius else vector.magnitude(o.size)) do
        -- Ein Tod kann andere mitnehmen, auch die Falle selbst
        if not e.alive then return end
        if not t.alive or t == e or not health.of(t) and not who.of(t) then continue end
        if self.hot[t] or not who.touches(t, at, o.radius, o.size, e.yaw) then continue end
        if not o.steady then self.hot[t] = 0.7 end
        local away = flat(t.pos - at)
        away = if vector.magnitude(away) > 0.05 then vector.normalize(away) else flat(t.forward) * -1
        local n = if o.steady then o.amount * dt else o.amount
        health.hurt(t, n, { by = e, dir = away, push = o.push, kind = o.kind })
    end
end
return Hurt
