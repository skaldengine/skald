-- The axe: raiders first, otherwise the nearest tree or rock. The numbers stand in balance.toml.
local health = require("skald/health")
local score = require("skald/score")
local board = require("skald/board")
local B = data("balance")
local hero = world:find("hero")
local hits = {} -- tree or rock → how many blows it still takes, 0 = it is falling
local M = {}
local cool = 0

local function fell(e, tree)
    local pos, yaw = e.pos, e.yaw
    e:collider(false)
    audio:play("boom", { pos = pos, vol = 0.4, pitch = if tree then 0.8 else 1.4 })
    if tree then world:spawn({ model = "stump", pos = flat(pos), rot = { yaw, 0, 0 } }) end
    go(function()
        -- A tree falls away from whoever felled it, a rock breaks where it lies
        local side = if vector.dot(e.forward, flat(pos - hero.pos)) > 0 then -1 else 1
        if tree then tween(0.9, function(k) if e.alive then e:rotate(yaw, side * 86 * k * k, 0) end end) end
        tween(0.6, function(k) if e.alive then e.dissolve = k end end)
        if e.alive then e:remove() end
    end)
end
local function harvest(e, dir)
    local tree = table.find(e.tags, "tree") ~= nil
    local kind = if tree then "wood" else "stone"
    local much = B[if tree then "tree" else "rock"]
    local at = flat(e.pos) + UP * 1.0 - dir * 0.4
    hits[e] = (hits[e] or much.hits) - 1
    score.add(kind, much[kind])
    board.pop(at + UP * 0.6, `+{much[kind]} {kind}`)
    audio:play("hit", { pos = at, vol = 0.5, pitch = if tree then rand(0.75, 0.85) else rand(1.2, 1.4) })
    fx:burst({ kind = "brocken", pos = at, count = 9, vel = UP * 1.5 - dir * 2, spread = 2, size = 0.035, life = 0.7,
        color = if tree then { 0.45, 0.30, 0.18, 1 } else { 0.4, 0.4, 0.4, 1 } })
    if hits[e] <= 0 then fell(e, tree) end
end
local function hit()
    local dir, struck = dir_of(hero.yaw), false
    -- Is it in front and close enough?
    local function meets(e, reach)
        local to = flat(e.pos - hero.pos)
        local far = vector.magnitude(to)
        return far < reach and (far < 0.5 or vector.dot(to / far, dir) > 0.35), far
    end
    for _, e in world:all("raider") do
        if health.of(e).dead or not meets(e, B.axe.reach) then continue end
        struck = true
        health.hurt(e, B.axe.damage, { by = hero, pos = e.pos + UP * 1.1, dir = dir, push = 3 })
        audio:play("hit", { pos = e.pos, vol = 0.6 })
        cam:shake(0.12)
        input:rumble(0.4, 0.4, 0.1)
    end
    if struck then return end
    local best, near = nil, 100
    for _, tag in { "tree", "rock" } do
        for _, e in world:all(tag) do
            local ok, far = meets(e, B.axe.reach + (if tag == "rock" then 0.4 else 0))
            if ok and far < near and hits[e] ~= 0 then best, near = e, far end
        end
    end
    if best then harvest(best, dir) end
end
function M.swing(dt)
    cool -= dt
    if cool > 0 or not input:down("attack") then return end
    cool = B.axe.every
    hero:play("strike", { speed = 1.5 })
    go(function()
        wait(0.23)
        if not health.of(hero).dead then hit() end
    end)
end
return M
