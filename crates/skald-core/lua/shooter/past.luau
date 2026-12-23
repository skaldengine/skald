-- Schüsse und Explosionen in der Aufzeichnung: merken, was man davon sah, und es beim Vorführen noch einmal zeigen
local impact = require("skald/shooter/impact")
-- `P.hide`: von diesen Figuren zeigt es keine Schüsse, nach ihrer Nummer
local P = { hide = {} }

local function flat(p) return { p.x, p.y, p.z } end
function P.shot(ev, at, who)
    if not tape.on then return end
    local ends = {}
    for i, dir in ev.dirs do
        local hits = ev.hits[i]
        local h = hits and hits[#hits]
        local p = if h then h.pos else ev.from + dir * 60
        ends[i] = { p.x, p.y, p.z, if h then h.surface else "" }
    end
    tape:note("fire", { at = flat(at), to = ends, size = ev.weapon.flash.size, who = who.id })
end
function P.blast(pos, b)
    if tape.on then tape:note("blast", { at = flat(pos), radius = b.radius }) end
end

local function shot(d)
    local at = v3(d.at[1], d.at[2], d.at[3])
    for i, p in d.to do
        local to = v3(p[1], p[2], p[3])
        local way = to - at
        if vector.magnitude(way) < 0.2 then continue end
        local dir = vector.normalize(way)
        fx:tracer({ from = at, to = to })
        if p[4] ~= "" then impact.hit({ pos = to, normal = -dir, surface = p[4], old = true }, dir, 1) end
        if i == 1 then impact.flash(at, dir, { size = d.size }) end
    end
end
on("tape", function(n)
    if n.name == "fire" then
        if not P.hide[n.data.who] then tape:into(function() shot(n.data) end) end
    elseif n.name == "blast" then
        local d = n.data
        tape:into(function() impact.blast(v3(d.at[1], d.at[2], d.at[3]), { radius = d.radius, sound = "" }) end)
    end
end)

return P
