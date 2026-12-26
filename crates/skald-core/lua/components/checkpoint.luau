local who = require("skald/who")

local Checkpoint = component({
    radius = slider(2, 0, 20, "m"),
    glow = may("list"),
    offset = v3(),
    sound = "",
    save = false,
    order = 0,
})
Checkpoint.saves = { "on" }
Checkpoint.help = {
    "Players come back here after they died",
    radius = "How close a player has to be",
    glow = "Its glow before and after somebody reached it, for example { 0, 4 }",
    offset = "Where players appear, measured from the object",
    sound = "Sound when somebody reaches it",
    save = "Saves the game as well",
    order = "Going back to a checkpoint with a lower number does not count",
}
local back = nil

function Checkpoint:start()
    self.k, self.o = 0, { order = self.order }
    if self.glow then self.object.glow = self.glow[1] end
    if not self.on then
        self.on = false
        return
    end
    if not back or self.order >= back.order then back = self end
    for _, p in who.all() do
        self:give(p)
    end
end
function Checkpoint:give(p)
    p.point = self
    require("skald/spawn").home(p.e, self.object.pos + self.offset, self.object.yaw)
end
function Checkpoint:tick(dt)
    local e = self.object
    for _, p in who.all() do
        if back == self and not p.point then self:give(p) end
        if p.dead or p.point == self or not who.touches(p.e, e.pos, self.radius) then continue end
        if p.point and self.order > 0 and p.point.o.order > self.order then continue end
        back = nil
        self:give(p)
        if self.sound ~= "" then audio:play(self.sound, { pos = e.pos }) end
        if self.save then require("skald/save").checkpoint(e.name) end
        emit("checkpoint", { who = e, by = p.e, name = e.name })
        if not e.alive then return end
    end
    self.on = false
    for _, p in who.all() do
        self.on = self.on or p.point == self
    end
    if self.glow then
        self.k = damp(self.k, if self.on then 1 else 0, 5, dt)
        e.glow = lerp(self.glow[1], self.glow[2], self.k)
    end
end

return Checkpoint
