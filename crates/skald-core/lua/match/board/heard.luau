-- Geräusche zum Sehen in einer Partie: Was die eigene Figur macht, fehlt, was von den eigenen Leuten kommt, ist blass.
-- Zeichen und Einstellung gehören `skald/earshot`.
local arms = require("skald/arms")
local earshot = require("skald/earshot")
local watch = require("skald/match/watch")

local function here(n)
    local g = require("skald/match").now
    for _, p in if g then g.locals else {} do
        if (if p.s.seat then p.s.seat.pane else 1) == n then return g, p end
    end
    return g, nil
end
function earshot.own(n)
    local g, p = here(n)
    local v = if p then p.eyes else g and g.viewer
    local q = v and watch.shown(v) or p
    return q and q.e
end
function earshot.weigh(h, n)
    local g, p = here(n)
    if not p or p.team == "" then return 1 end
    for _, q in g.players do
        if q == p or q.team ~= p.team or not q.alive or q.e.net.hidden then continue end
        if vector.magnitude(q.e.pos + UP - h.pos) < 2 then return 0.4 end
    end
    return 1
end
-- Wie die Klänge einer Waffe heißen, weiß nur sie
on("fire", function(ev)
    local w = if settings:get("access.sounds") then arms.now(ev.s.arms) else nil
    if not w or w.kind == "blade" or w.name ~= ev.weapon then return end
    local x = w.sound
    if earshot.names[x.fire] then return end
    for _, k in { "fire", "far" } do
        if x[k] ~= "" then earshot.names[x[k]] = "shot" end
    end
    for _, k in { "room", "tail", "pass", "shell", "glance" } do
        if x[k] ~= "" and not earshot.names[x[k]] then earshot.names[x[k]] = "" end
    end
end)
