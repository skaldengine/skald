-- Merkt, wer einen Raum betritt und verlässt
local who = require("skald/who")
local Trigger = { keys = { size = v3(1, 1, 1), radius = 0, who = "player", once = false, sends = "" } }

function Trigger.new() return { on = false, inside = {} } end
function Trigger:tick()
    if self.done then return end
    local e, o = self.e, self.o
    local name = e.name -- was `entered` auslöst, darf das Ding entfernen
    local pos, reach = e.pos, if o.radius > 0 then o.radius else vector.magnitude(o.size)
    local now = {}
    for _, t in who.within(o.who, pos, reach) do
        if t ~= e and who.touches(t, pos, o.radius, o.size, e.yaw) then table.insert(now, t) end
    end
    local before = self.inside
    self.inside, self.on = now, #now > 0
    for _, t in now do
        if table.find(before, t) then continue end
        local ev = { who = e, by = t, name = name }
        emit("entered", ev)
        if o.sends ~= "" then emit(o.sends, ev) end
        if o.once then
            self.done = true
            return
        end
    end
    for _, t in before do
        if not table.find(now, t) then emit("left", { who = e, by = t, name = name }) end
    end
end
function Trigger:state() return { done = self.done, on = self.on } end
function Trigger:restore(s)
    self.done, self.on = s.done, s.on
end
return Trigger
