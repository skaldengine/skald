-- Türen mit `hours`: morgens aufgeschlossen, abends zugeschlossen. Wer in seinen Angaben ihren Schlüssel hat,
-- `keys = ["shop_door"]`, kommt immer hindurch.
local clock = require("skald/ai/spots/clock")
local D = {}
local list, next_look = nil, 0

function D.update()
    if time.now < next_look then return end
    next_look = time.now + 0.5
    if not list then
        if not nav.ready then return end
        list = nav:timed_doors()
    end
    for _, d in list do
        local open = clock.between(d.hours)
        if d.open == open then continue end
        d.open = open
        nav:lock(d.name, not open)
        if not open then nav:close(d.name) end
        emit("ai:door", { name = d.name, open = open, who = world:find(d.name) })
    end
end

return D
