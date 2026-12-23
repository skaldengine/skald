-- Workers: walk, break ore, bring it home. What one is doing stands in list[e].does.
local score = require("skald/score")
local B = data("balance").worker
local M = { list = {} } -- entity → { does, mark, ore }
local core = world:find("core")

function M.make(pos)
    local e = world:spawn({
        character = "worker",
        pos = pos,
        tags = { "worker" },
        parts = { health = { hp = B.hp, team = "us", regen = 5, after = 6 } },
    })
    local mark = world:spawn({ model = "mark", pos = pos, glow = 1, rt = false })
    mark.visible = false
    M.list[e] = { does = "wait", mark = mark }
    return e
end
function M.walk(e, to, near) e:go_to(to, { speed = B.speed, near = near or 0.3, accel = 12, turn = 480 }) end
function M.gather(e, w, ore)
    w.does, w.ore = "to ore", ore
    M.walk(e, ore.pos, 1.0)
end
function M.nearest(pos, tag)
    local best, far = nil, math.huge
    for _, e in world:all(tag) do
        local d = dist(e.pos, pos)
        if d < far then best, far = e, d end
    end
    return best, far
end
local DOES = {}
DOES["to ore"] = function(e, w)
    if dist(e.pos, w.ore.pos) < 1.35 then
        e:halt()
        e:play("dig")
        w.does, w.t = "dig", 0
    end
end
DOES["dig"] = function(e, w, dt)
    w.t += dt
    e.yaw = yaw_to(e.pos, w.ore.pos)
    if w.t < B.secs then return end
    w.load = B.load
    w.ore.glow = 2.5
    go(function() tween(0.5, function(k) w.ore.glow = 2.5 - 1.8 * k end) end)
    audio:play("click", { pos = e.pos, vol = 0.4, pitch = rand(1.3, 1.6) })
    w.does = "home"
    M.walk(e, core.pos * v3(1, 0, 1), 1.7)
end
DOES["home"] = function(e, w)
    if dist(e.pos, core.pos) > 2.2 then return end
    score.add("ore", w.load)
    w.load = 0
    core.glow = 3
    fx:burst({ kind = "funke", pos = core.pos, count = 8, vel = UP, spread = 2, size = 0.02, life = 0.5,
        color = { 6, 3, 0.8, 1 } })
    M.gather(e, w, w.ore)
end
function M.tick(dt)
    -- In the order of the world, a table of entities has none: only so a recording plays the same again
    for _, e in world:all("worker") do
        local w = M.list[e]
        if not w then continue end
        if DOES[w.does] then DOES[w.does](e, w, dt) end
        w.mark.pos = e.pos
    end
end
return M
