-- Die Waffe in den Händen einer Figur, von außen gesehen. `[hold]` steht ganz in den Achsen des Modells:
-- Lauf nach −z, oben y. In der Faust liegt der Stab entlang x, die Knöchel zeigen nach z.
local arms = require("skald/arms")
local C = {}

local function vec(t) return v3(table.unpack(t)) end
-- Griff eines Gewehrs steht im Stab der Faust und lehnt um `tilt`, eine Klinge verlängert den Stab
local function turned(w)
    local h = w.hold
    if h.rot then return vec(h.rot) end
    return if w.kind == "blade" then v3(-90, 0, 90) else v3(180 + h.tilt, 0, 90)
end
-- Wie `rot` überall: um y, dann x, dann z
local function turn(r, p)
    local cy, sy = math.cos(math.rad(r.x)), math.sin(math.rad(r.x))
    local cx, sx = math.cos(math.rad(r.y)), math.sin(math.rad(r.y))
    local cz, sz = math.cos(math.rad(r.z)), math.sin(math.rad(r.z))
    local x, y, z = p.x * cz - p.y * sz, p.x * sz + p.y * cz, p.z
    y, z = y * cx - z * sx, y * sx + z * cx
    return v3(x * cy + z * sy, y, z * cy - x * sy)
end
-- Ein Punkt des Modells in den Achsen der Faust
local function at(w, p) return turn(turned(w), (p - vec(w.hold.grip)) * w.hold.scale) end

function C.left(s, w) s.e:grip(if w.hold.left then at(w, vec(w.hold.left)) else nil) end

function C.take(s)
    local l, w = s.look, arms.now(s.arms)
    if l.gun then l.gun:remove() end
    l.gun, l.name, l.w = nil, w and w.name, w
    if not w or w.hold.model == "" then return end
    l.gun = world:spawn({ model = w.hold.model, scale = w.hold.scale, pos = s.e.pos })
    l.gun:attach(s.e, "hand", at(w, v3(0, 0, 0)), turned(w))
    l.gun.unseen = s.e.unseen
    C.left(s, w)
end
-- Rückstoß schiebt die Waffe in der Hand nach hinten
function C.kick(s, dt)
    local l = s.look
    if not l.gun then return end
    l.back = l.back * math.exp(-16 * dt)
    if l.back > 0.001 or l.moved then
        l.gun:attach(s.e, "hand", at(l.w, v3(0, 0, l.back / l.w.hold.scale)), turned(l.w))
        l.moved = l.back > 0.001
    end
end

return C
