local who = require("skald/who")

local Trigger = component({
    size = v3(1, 1, 1),
    radius = slider(0, 0, 50, "m"),
    who = "player",
    once = false,
    sends = "",
})
Trigger.saves = { "done", "on" }
Trigger.help = {
    "Notices who comes in and who leaves",
    size = "Half edges of the room around the object",
    radius = "A ball of this size instead of a box",
    who = "Whom it notices: player, any, a tag or a name",
    once = "Only the first time",
    sends = "Event that it sends as well when somebody comes in",
}

function Trigger:start() self.on, self.inside = self.on or false, {} end
function Trigger:tick()
    if self.done then return end
    local e = self.object
    local name, path, pos = e.name, e.path, e.pos
    local now = {}
    for _, t in who.within(self.who, pos, if self.radius > 0 then self.radius else vector.magnitude(self.size)) do
        if t ~= e and who.touches(t, pos, self.radius, self.size, e.yaw) then table.insert(now, t) end
    end
    local before = self.inside
    self.inside, self.on = now, #now > 0
    for _, t in now do
        if table.find(before, t) then continue end
        local event = { who = e, by = t, name = name, path = path }
        emit("entered", event)
        if self.sends ~= "" then emit(self.sends, event) end
        if self.once then
            self.done = true
            return
        end
    end
    for _, t in before do
        if not table.find(now, t) then emit("left", { who = e, by = t, name = name, path = path }) end
    end
end

return Trigger
