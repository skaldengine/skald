-- Womit ein Begleiter kämpft. Dem, dem er folgt, schießt er nicht in den Rücken.
local parts = require("skald/ai/parts")
local frame = require("skald/ai/frame")

-- Steht der Anführer zwischen ihm und dem Ziel?
local function clear(me)
    local lead = me.lead
    if not lead or not lead.alive then return true end
    local d, a = flat(me.foe.pos - me.e.pos), flat(lead.pos - me.e.pos)
    local far = vector.magnitude(d)
    if far < 0.1 then return true end
    local t = vector.dot(a, d) / far
    return t < 0 or t > far or vector.magnitude(a - d * (t / far)) > 0.6
end
-- Was er kann: mit der Klinge, mit dem Bogen oder beides, dann der Bogen auf Entfernung
return function(o)
    if not o.bow then return if o.attacks then frame.blades(o) else {} end
    local both, near = o.attacks ~= nil, (o.bow.range or { 7, 32 })[1]
    local list = if both then frame.blades(o) else {}
    for _, x in list do
        if x.name == "close in" then
            local want = x.want
            x.want = function(me)
                if me.foe.seen and parts.foe_dist(me) > near then return 0, "shoots from here" end
                return want(me)
            end
        end
    end
    for _, x in frame.bows(o) do
        if x.name == "shoot" then
            local want = x.want
            x.want = function(me)
                if both and parts.foe_dist(me) < near then return 0, "too close" end
                if not clear(me) then return 0, "somebody is in the way" end
                return want(me)
            end
        elseif both and x.name ~= "keep watch" then
            continue
        end
        table.insert(list, x)
    end
    return list
end
