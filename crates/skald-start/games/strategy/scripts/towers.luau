-- Towers: where one fits, how one shoots, and what happens when it falls.
local health = require("skald/health")
local B = data("balance").turret
local M = {}
local list = {} -- the foot of a tower → its head, and when it may shoot again
local ghost, ghost_head = nil, nil
local BLUE = { 0.4, 1.2, 1.6, 1 }

function M.fits(at)
    if not at or vector.magnitude(flat(at)) > 34 then return false end
    for _, e in world:near(at, 1.6) do
        -- Whoever stands there steps aside
        local ours = e == ghost or e == ghost_head or e.model == "mark" or e.name == "clearing"
        if e.height == 0 and not ours then return false end
    end
    return true
end
-- The tower one is about to build, green where it fits. nil hides it
function M.show(at, ok)
    if not at then
        if ghost then ghost.visible, ghost_head.visible = false, false end
        return
    end
    if not ghost then
        ghost = world:spawn({ model = "turret", rt = false })
        ghost_head = world:spawn({ model = "turret_head", rt = false })
    end
    for _, e in { ghost, ghost_head } do
        e.visible, e.dissolve = true, 0.45
        e.tint = if ok then { 0.3, 1.0, 0.5, 0.7 } else { 1.0, 0.2, 0.1, 0.7 }
    end
    ghost.pos, ghost_head.pos = at, at + UP * 0.97
    fx:ring({ pos = at + UP * 0.05, from = B.range, to = B.range, width = 0.06, life = 0.03, color = BLUE })
end
function M.build(at)
    local e = world:spawn({
        model = "turret",
        pos = at,
        tags = { "tower" },
        collider = { shape = "cylinder", size = { 0.5, 0.5 }, offset = { 0, 0.5, 0 } },
        parts = { health = { hp = B.hp, team = "us" } },
    })
    local head = world:spawn({ model = "turret_head", pos = at + UP * 0.97, glow = 1 })
    list[e] = { head = head, wait = 0.6, yaw = 0 }
    audio:play("build", { pos = at })
    local brown = { 0.5, 0.42, 0.3, 0.5 }
    fx:burst({ kind = "dust", pos = at, count = 26, spread = 2.4, size = 0.25, grow = 2, life = 0.9, color = brown })
    go(function()
        tween(0.35, function(k)
            if e.alive then e.scale, head.scale = 0.6 + 0.4 * k, 0.6 + 0.4 * k end
        end)
    end)
end
-- Was that one of ours? Then it is gone now
function M.fell(e)
    local t = list[e]
    if not t then return false end
    list[e] = nil
    audio:play("boom", { pos = e.pos, vol = 0.7 })
    local up = UP * 3
    fx:burst({ kind = "chunks", pos = e.pos + UP, count = 40, vel = up, spread = 4, size = 0.08, life = 1 })
    t.head:remove()
    e:remove()
    return true
end
function M.tick(dt)
    for _, e in world:all("tower") do
        local t = list[e]
        if not t then continue end
        t.wait -= dt
        local best, far = nil, B.range
        for _, r in world:all("raider") do
            local h = health.of(r)
            local d = dist(r.pos, e.pos)
            if h and not h.dead and d < far then best, far = r, d end
        end
        if not best then
            t.yaw += 20 * dt
            t.head.yaw = t.yaw
            continue
        end
        local want = wrap(yaw_to(e.pos, best.pos) - t.yaw)
        t.yaw += clamp(want, -260 * dt, 260 * dt)
        t.head.yaw = t.yaw
        if t.wait > 0 or math.abs(want) > 6 then continue end
        t.wait = B.every
        local dir = dir_of(t.yaw)
        local from, to = t.head.pos + UP * 0.18 + dir * 1.05, best.pos + UP * 1.1
        health.hurt(best, B.damage, { by = e, pos = to, dir = dir, push = 1 })
        fx:bolt({ from = from, to = to, color = { 1.6, 4.5, 7, 1 }, width = 0.03, life = 0.08, jag = 0, light = 4 })
        fx:burst({ kind = "sparks", pos = to, count = 8, spread = 3,
            size = 0.012, life = 0.3, color = { 3, 7, 10, 1 } })
        audio:play("shot", { pos = from, vol = 0.35, pitch = rand(1.2, 1.35) })
    end
end
return M
