-- Those who come at night. They want the fire, go for whoever stands close, and break what is in their way.
local health = require("skald/health")
local build = require("build") -- scripts/build.luau
local B = data("balance").raider
local fire, hero = world:find("fire"), world:find("hero")
local M = { list = {} } -- entity → what it is doing

function M.make(pos)
    local e = world:spawn({
        character = "raider",
        pos = pos,
        tags = { "raider" },
        paint = { wood = "wood_dark", cloak = "cloak_dark" },
        parts = { health = { hp = B.hp, team = "wild" } },
    })
    M.list[e] = { speed = rand(B.speed[1], B.speed[2]), blow = 0, think = rand(0, 0.4), wall = nil }
    e.dissolve = 1
    go(function()
        tween(0.7, function(k)
            if e.alive then e.dissolve = 1 - k end
        end)
    end)
    return e
end
-- There is no way. Then whatever is closest has to go
on("blocked", function(ev)
    local r = M.list[ev.who]
    if r then r.wall = build.near(ev.who.pos, 2.1) end
end)
on("hurt", function(ev)
    local r = M.list[ev.who]
    if r then r.blow = math.max(r.blow, 0.7) end
end)

local function away(e, from) return vector.magnitude(flat(e.pos - from.pos)) end
local function strike(e, r, goal, amount, reach)
    r.blow = B.every
    e.yaw = yaw_to(e.pos, goal.pos)
    e:play("strike")
    go(function()
        wait(0.3)
        if not e.alive or not goal.alive or health.of(e).dead or away(e, goal) > reach * 1.2 then return end
        -- A piece that breaks is gone at once
        local at = goal.pos
        health.hurt(goal, amount, { by = e, dir = vector.normalize(flat(goal.pos - e.pos)),
            push = if goal == hero then 3 else 0 })
        if goal ~= hero then audio:play("hit", { pos = at, vol = 0.4, pitch = 0.7 }) end
    end)
end
local function think(e, r)
    r.think = 0.4
    -- What stands under the feet
    local under, spot = build.at(e.pos)
    if under and spot.piece.pricks then
        health.hurt(e, spot.piece.pricks, { by = under, kind = "stakes" })
        health.hurt(under, spot.piece.pricks / 2, { by = e })
        if not e.alive or health.of(e).dead then return end
    end
    if r.wall and (not r.wall.alive or away(e, hero) < B.reach) then r.wall = nil end
    if r.wall then return end
    r.goal = if not health.of(hero).dead and away(e, hero) < B.sees then hero else fire
    e:go_to(flat(r.goal.pos), {
        speed = r.speed,
        near = if r.goal == hero then B.reach * 0.75 else 1.4,
        turn = 420,
        accel = 9,
    })
    e:look(if r.goal == hero then hero else nil)
end
function M.tick(dt)
    -- In the order of the world, a table of entities has none: only so a recording plays the same again
    for _, e in world:all("raider") do
        local r = M.list[e]
        if not r or health.of(e).dead then continue end
        r.blow -= dt
        r.think -= dt
        if r.think <= 0 then think(e, r) end
        if r.blow > 0 or health.of(e).dead then continue end
        if away(e, hero) < B.reach and not health.of(hero).dead then
            strike(e, r, hero, B.damage, B.reach)
        elseif r.wall then
            if r.wall.alive then strike(e, r, r.wall, B.breaks, 2.1) end
        elseif away(e, fire) < 1.8 then
            strike(e, r, fire, B.stamps, 1.8)
        end
    end
end
-- Was that one of them? Then it lies down and is gone
function M.fell(e)
    if not M.list[e] then return false end
    M.list[e] = nil
    e:halt()
    e:play("fall", { hold = true })
    e.hurtable, e.solid = false, false
    audio:play("hit", { pos = e.pos })
    go(function()
        wait(1.2)
        tween(1.0, function(k)
            if e.alive then e.dissolve = k end
        end)
        wait(1.0)
        if e.alive then e:remove() end
    end)
    return true
end
-- The sun is up, whoever is left has had enough
function M.leave()
    for _, e in world:all("raider") do
        if M.list[e] then health.kill(e, nil, "dawn") end
    end
end
return M
