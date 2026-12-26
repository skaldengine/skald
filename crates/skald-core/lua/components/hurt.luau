local signals = require("skald/signals")
local who = require("skald/who")

local Hurt = component({
    amount = slider(10, 0, 1000),
    steady = false,
    size = v3(0.5, 0.5, 0.5),
    radius = slider(0, 0, 50, "m"),
    who = "any",
    push = slider(0, 0, 50),
    needs = may("list"),
    any = false,
    beat = may("list"),
    move = v3(),
    offset = v3(),
    kind = "trap",
    sound = "",
})
Hurt.main = "amount"
Hurt.help = {
    "Hurts whoever touches it: spikes, lava, a saw, fire",
    amount = "Health that a touch costs",
    steady = "Hurts all the time, amount counts for each second",
    size = "Half edges of the room in which it hurts",
    radius = "A ball of this size instead of a box",
    who = "Whom it hurts: player, any, a tag or a name",
    push = "How hard it pushes away",
    needs = "Switches, triggers or signals that turn it on",
    any = "One of them is enough",
    beat = "Seconds on, seconds off and where it begins, for example { 1, 2, 0 }",
    move = "How far it draws back while it is off",
    offset = "Middle of the room, measured from the object",
    kind = "Word that events carry as the reason",
    sound = "Sound when it turns on",
}

function Hurt:start()
    if self.beat and #self.beat < 2 then
        error("hurt.beat needs two numbers: seconds on and seconds off, for example { 1, 2 }", 0)
    end
    self.home = self.object.local_pos
    self.time, self.on, self.k, self.hot = self.beat and self.beat[3] or 0, true, 1, {}
end
function Hurt:tick(dt)
    local e = self.object
    self.time += dt
    local was = self.on
    self.on = signals.ready(self)
    if self.beat then self.on = self.on and self.time % (self.beat[1] + self.beat[2]) < self.beat[1] end
    if self.on and not was and self.sound ~= "" then audio:play(self.sound, { pos = e.pos }) end
    local at = e.pos + self.offset
    if vector.magnitude(self.move) > 0 then
        self.k = clamp(self.k + (if self.on then dt / 0.09 else -dt / 0.35), 0, 1)
        e.local_pos = self.home
        at = e.pos + self.offset
        e.local_pos = self.home + self.move * (1 - smooth(self.k))
    end
    for t, left in self.hot do
        self.hot[t] = if left > dt then left - dt else nil
    end
    if self.on then self:strike(at, dt) end
end
function Hurt:strike(at, dt)
    local e, health = self.object, require("skald/health")
    for _, t in who.within(self.who, at, if self.radius > 0 then self.radius else vector.magnitude(self.size)) do
        if not e.alive then return end
        if not t.alive or t == e or not health.of(t) and not who.of(t) then continue end
        if self.hot[t] or not who.touches(t, at, self.radius, self.size, e.yaw) then continue end
        if not self.steady then self.hot[t] = 0.7 end
        local away = flat(t.pos - at)
        away = if vector.magnitude(away) > 0.05 then vector.normalize(away) else flat(t.forward) * -1
        local amount = if self.steady then self.amount * dt else self.amount
        health.hurt(t, amount, { by = e, dir = away, push = self.push, kind = self.kind })
    end
end

return Hurt
