local shooter = require("skald/shooter")
local bounds = require("skald/match/bounds")
local R = {}
local BEAT = 0.5
R.weapon = "outside the circle"
R.KEYS = { wait = 60, close = 30, radius = 0, damage = 5 }

local function whole(c)
    local a = c.bounds.area
    return v3((a[1] + a[3]) / 2, 0, (a[2] + a[4]) / 2), math.sqrt((a[3] - a[1]) ^ 2 + (a[4] - a[2]) ^ 2) / 2
end
function R.check(c, at, bad)
    if #c.ring == 0 then return end
    if #c.bounds.area == 0 then
        bad(`{at}: [[ring]] needs [bounds] area = [x, z, x, z], the first circle goes around it`)
        c.ring = {}
        return
    end
    local _, last = whole(c)
    for i, x in c.ring do
        if x.wait < 0 or x.close < 0 or x.damage < 0 or x.radius < 0 then
            bad(`{at}: [[ring]] {i}: wait, close, radius and damage cannot be negative`)
        end
        if x.radius >= last then
            local before = string.format("%.0f", last)
            bad(`{at}: [[ring]] {i}: radius = {x.radius} has to be smaller than the circle before it, {before} m`)
        end
        last = x.radius
    end
end

function R.now(s)
    if not s.closing or s.close <= 0 then return s.from, s.r0 end
    local k = clamp(1 - s.left / s.close, 0, 1)
    return lerp(s.from, s.to, k), lerp(s.r0, s.r1, k)
end
function R.past(g, pos)
    local s = g.s.ring
    if not s then return nil end
    local mid, r = R.now(s)
    local d = dist(pos, mid) - r
    return if d > 0 then d else nil
end

function R.stand(g, pos)
    if not nav.ready then return pos end
    local home = g.cfg.spawn[1].pos
    for _, y in { world:ground(pos.x, pos.z), home.y } do
        local p = nav:spot(v3(pos.x, y, pos.z))
        if p and dist(p, pos) < 4 and nav:reach(home, p) then return p end
    end
    return nil
end
local stand = R.stand
local function next_mid(g, from, r0, r1)
    for _ = 1, 16 do
        local pos = from + dir_of(rand(0, 360)) * ((r0 - r1) * math.sqrt(rand()))
        pos = stand(g, bounds.inside(g.cfg, pos, r1))
        if pos and dist(pos, from) <= r0 - r1 then return pos end
    end
    return from
end
local function stage(g, i, from, r0)
    local x = g.cfg.ring[i]
    if not x then
        return { i = i, closing = false, left = math.huge, close = 0, from = from, r0 = r0, to = from, r1 = r0 }
    end
    return {
        i = i, closing = false, left = x.wait, close = x.close, from = from, r0 = r0,
        to = next_mid(g, from, r0, x.radius), r1 = x.radius,
    }
end
function R.begin(g)
    g.s.ring = nil
    if #g.cfg.ring == 0 then return end
    local mid, r = whole(g.cfg)
    g.s.ring = stage(g, 1, mid, r)
end

local function burn(g, dt)
    local x = g.cfg.ring[math.min(g.s.ring.i, #g.cfg.ring)]
    for _, p in table.clone(g.players) do
        if not p.alive or not R.past(g, p.e.pos) then
            p.sear = 0
            continue
        end
        p.sear = (p.sear or 0) + dt
        if p.sear < BEAT then continue end
        p.sear -= BEAT
        p.s:hurt(x.damage * BEAT, { weapon = R.weapon, armour = 1, pos = p.s:eye(), dir = UP })
    end
end
function R.step(g, dt)
    local s = g.s.ring
    if not s or dt <= 0 or g.s.phase ~= "live" then return end
    s.left = math.max(0, s.left - dt)
    if not shooter.decides then return end
    if s.left <= 0 then
        if s.closing then
            g.s.ring = stage(g, s.i + 1, s.to, s.r1)
            emit("match:ring", { what = "closed", i = s.i, last = s.i >= #g.cfg.ring })
        else
            s.closing, s.left = true, s.close
            emit("match:ring", { what = "closes", i = s.i, secs = s.close })
        end
    end
    burn(g, dt)
end

local function haven(g, p, s)
    local h = p.haven
    if h and h.i == s.i and h.to == s.to then return h.pos end
    local way = flat(p.e.pos - s.to)
    local far = vector.magnitude(way)
    local side = if far > 0.1 then way / far else dir_of(rand(0, 360))
    local pos
    for _ = 1, 6 do
        pos = stand(g, s.to + side * (s.r1 * rand(0.2, 0.75)) + dir_of(rand(0, 360)) * (s.r1 * 0.2))
        if pos then break end
    end
    pos = pos or stand(g, s.to) or s.to
    p.haven = { i = s.i, to = s.to, pos = pos }
    return pos
end
function R.keep(g, p, goal)
    local s = g.s.ring
    if not s or g.s.phase ~= "live" then return goal end
    local pos = p.e.pos
    local out = R.past(g, pos)
    local need = math.max(0, dist(pos, s.to) - s.r1) / 3
    local soon = s.closing or s.left < need + 6
    if out or need > 0 and soon then
        return {
            pos = haven(g, p, s), radius = clamp(s.r1 * 0.2, 1.2, 6), urgent = true, run = out ~= nil,
            why = if out then "back into the circle" else "moves with the circle",
        }
    end
    if not goal then return nil end
    local mid, r = R.now(s)
    if soon then mid, r = s.to, s.r1 end
    local far = dist(goal.pos, mid)
    if far <= r then return goal end
    goal = table.clone(goal)
    local at = mid + flat(goal.pos - mid) * (math.max(r - 3, r * 0.5) / far)
    goal.pos = stand(g, at) or haven(g, p, s)
    goal.use = nil
    return goal
end

return R
