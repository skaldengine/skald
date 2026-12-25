local arms = require("skald/arms")
local C = {}

local function vec(t) return v3(table.unpack(t)) end
local function turned(w)
    local h = w.hold
    if h.rot then return vec(h.rot) end
    return if w.kind == "blade" then v3(-90, 0, 90) else v3(180 + h.tilt, 0, 90)
end
local function turn(r, p)
    local cy, sy = math.cos(math.rad(r.x)), math.sin(math.rad(r.x))
    local cx, sx = math.cos(math.rad(r.y)), math.sin(math.rad(r.y))
    local cz, sz = math.cos(math.rad(r.z)), math.sin(math.rad(r.z))
    local x, y, z = p.x * cz - p.y * sz, p.x * sz + p.y * cz, p.z
    y, z = y * cx - z * sx, y * sx + z * cx
    return v3(x * cy + z * sy, y, z * cy - x * sy)
end
local function at(w, p) return turn(turned(w), (p - vec(w.hold.grip)) * w.hold.scale) end

C.rest = { rifle = v3(-0.62, -0.22, -0.75), pistol = v3(-0.18, -0.62, -0.76) }
function C.hold(s, w, up)
    local l = s.look
    if not w or w.kind == "blade" or not l.gun then
        s.e:grip(nil)
        return
    end
    local rest = C.rest[w.hold.pose] or C.rest.rifle
    local f, r = dir_of(s.e.yaw), s.e.right
    local dir = vector.normalize(r * rest.x + UP * rest.y - f * rest.z)
    if up > 0 then dir = vector.normalize(dir + (s:aim() - dir) * smooth(up)) end
    l.aim.aim = dir
    s.e:grip(l.left, l.aim)
end

function C.take(s)
    local l, w = s.look, arms.now(s.arms)
    if l.gun then l.gun:remove() end
    l.gun, l.name, l.w = nil, w and w.name, w
    if not w or w.hold.model == "" then return end
    l.gun = world:spawn({ model = w.hold.model, scale = w.hold.scale, pos = s.e.pos })
    l.gun:attach(s.e, "hand", at(w, v3(0, 0, 0)), turned(w))
    local r = turned(w)
    l.left = w.hold.left and at(w, vec(w.hold.left)) or nil
    l.aim = { line = turn(r, v3(0, 0, -1)), up = turn(r, v3(0, 1, 0)) }
    C.hold(s, w, l.up)
end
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
