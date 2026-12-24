-- The guardian: walks up, strikes the ground or leaps, then rests. Each of it can be seen coming.
-- Numbers: balance.toml.
local show = require("show")
local wanderer = require("wanderer")
local rules = data("balance").warden
local M = { awake = false, hp = rules.hp, most = rules.hp }
local e = world:all("warden")[1]
local home, size = e.pos, v2(rules.size[1], rules.size[2])
local waves = {}
local WAVE = v2(0.9, 0.9)
local running, struck = nil, 0 -- what he is doing right now; seconds until the next hit counts
local ended -- f(), when he falls

local function clear()
    if running then stop(running) end
    running = nil
    for _, w in waves do
        w.e:remove()
    end
    waves = {}
end
-- Back to where he sits, for the next try
function M.reset()
    clear()
    M.awake, M.hp = false, rules.hp
    local gone = store.run.boss
    e:teleport(home)
    e.vel, e.flip, e.dissolve = v2(0, 0), true, 0
    e:play(if gone then "fallen" else "tired")
    e:collider(not gone)
    e:light({ power = if gone then 0 else 0.9 })
end

local function wave(at, dir)
    local w = world:spawn({ tags = { "wave" }, sprite = { image = "wave", order = 5, glow = 1.5 }, pos = at,
        light = { pos = v3(0, 0.6, 0.7), color = { 1, 0.6, 0.25 }, power = 1, range = 4, shadow = false } })
    w.flip = dir < 0
    table.insert(waves, { e = w, dir = dir })
end
local function crash(at)
    cam:shake(0.5)
    show.sound("boom", 0.6, 1.2)
    show.dust(at, 26, 3)
    show.sparks(at + v2(0, 0.2), 30, show.gold, 6)
end

local function toward() return if wanderer.who.pos.x < e.pos.x then -1 else 1 end
local function face() e.flip = toward() < 0 end

local moves = {}
function moves.walk(speed)
    face()
    e:play("walk", { speed = speed })
    for _ = 1, 24 do
        if math.abs(wanderer.who.pos.x - e.pos.x) < 3.2 then break end
        e.vel = v2(toward() * rules.speed * speed, e.vel.y)
        face()
        wait(0.05)
    end
    e.vel = v2(0, e.vel.y)
end
-- Both fists to the ground: a wave to each side in the second half, one to the front before
function moves.slam(speed)
    face()
    e:play("raise", { again = true })
    wait(rules.windup / speed)
    e:play("slam", { again = true })
    local dir = if e.flip then -1 else 1
    local at = e.pos + v2(dir * 2.4, 0)
    crash(at)
    if show.touch(at, v2(2.6, 2.4), wanderer.who.pos, wanderer.who.size) then wanderer.hurt(e.pos) end
    wave(at, dir)
    if speed > 1 then wave(e.pos - v2(dir * 1.4, 0), -dir) end
    wait(0.5 / speed)
end
-- A leap to where the hero stands now
function moves.leap(speed)
    face()
    e:play("tired")
    wait(0.45 / speed)
    e:play("jump")
    show.sound("jump", 0.6, 0.5)
    local secs, high = 0.9, 13.5
    e.vel = v2(clamp(wanderer.who.pos.x - e.pos.x, -12, 12) / secs, high)
    wait(0.2)
    while not e.grounded do
        wait(0.02)
    end
    e.vel = v2(0, 0)
    e:play("slam", { again = true })
    crash(e.pos)
    wave(e.pos + v2(1.4, 0), 1)
    wave(e.pos - v2(1.4, 0), -1)
    wait(0.5 / speed)
end

local PLAN = { "slam", "leap", "slam", "slam", "leap" }
local function fight()
    wait(1.0)
    local i = 0
    while true do
        for _ = 1, if M.hp * 2 > rules.hp then 2 else 3 do
            local speed = if M.hp * 2 > rules.hp then 1 else 1 / rules.hurry
            i += 1
            moves.walk(speed)
            moves[PLAN[(i - 1) % #PLAN + 1]](speed)
        end
        e:play("tired")
        wait(rules.rest)
    end
end

function M.wake(done)
    ended, M.awake = done, true
    face()
    e:play("raise", { again = true })
    cam:shake(0.4)
    show.sound("boom", 0.5, 0.6)
    running = go(fight)
end

local function fall()
    clear()
    M.awake, store.run.boss = false, true
    e.vel = v2(0, 0)
    e:play("tired")
    go(function()
        for i = 1, 6 do
            show.sparks(e.pos + v2(rand(-1.5, 1.5), 0.5 + rand() * 3), 36, show.gold, 6)
            show.sound("hit", 0.5, 0.5 + i * 0.1)
            cam:shake(0.2)
            wait(0.18)
        end
        e:play("fallen")
        e:collider(false)
        crash(e.pos)
        e:light({ power = 0 })
        ended()
    end)
end
wanderer.on_strike(function(at, reach, way)
    if not M.awake or struck > 0 or not show.touch(at, reach, e.pos, size) then return false end
    M.hp, struck = M.hp - 1, 0.1
    e:flash({ 1, 0.9, 0.7 }, 0.1)
    show.sparks(at + v2(way.x * 0.6, reach.y / 2), 14, show.gold, 5)
    show.sound("hit", 0.5, 0.8)
    cam:shake(0.12)
    if M.hp <= 0 then fall() end
    return true
end)

function M.step(dt)
    struck = math.max(struck - dt, 0)
    local who = wanderer.who
    for i = #waves, 1, -1 do
        local w = waves[i]
        local at = w.e.pos + v2(w.dir * rules.wave * dt, 0)
        if world:ray(at + v2(0, 0.5), v2(w.dir, 0), 0.5, e) then
            show.dust(at, 10, 2)
            w.e:remove()
            table.remove(waves, i)
            continue
        end
        w.e.pos = at
        if show.touch(at, WAVE, who.pos, who.size * 0.8) then wanderer.hurt(at) end
    end
    if M.awake and wanderer.hero.state ~= "dash" and show.touch(e.pos, size * 0.85, who.pos, who.size * 0.9) then
        wanderer.hurt(e.pos)
    end
end

return M
