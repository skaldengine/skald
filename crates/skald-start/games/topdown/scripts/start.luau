-- Belongs to scenes/start.toml. You see the yard from above, aim with the mouse or the right stick, and hold out.
-- The numbers stand in balance.toml.
local player = require("skald/player")
local health = require("skald/health")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")
local parts = require("skald/parts")
local phase = require("skald/phase")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local B = data("balance")
local hero = world:find("hero")
local gun = world:find("hero_weapon") -- the engine calls it that: the weapon of "hero"
local me = player.new(hero, {
    kind = "top",
    view = { dist = 11.5, pitch = 54, fov = 44 },
    move = { speed = 4.6, dash = { speed = 15, wait = 1.1 } },
})
local enemies = {} -- entity → { speed, blow }
local wave, number = nil, 0
local cool, heat, hit = 0, 0, 0
local record = false
local function again() world:load("start") end

-- Enemies ---------------------------------------------------------------------
local function enemy(pos)
    local e = world:spawn({
        character = "hunted",
        pos = pos,
        tags = { "enemy" },
        paint = { wood = "wood_dark", cloak = "cloak_dark" },
        parts = { health = { hp = B.enemy.hp, team = "night" } },
    })
    enemies[e] = { speed = rand(B.enemy.speed[1], B.enemy.speed[2]), blow = 0, think = rand(0, 0.3) }
    e.dissolve = 1
    tween(0.7, function(k) if e.alive then e.dissolve = 1 - k end end)
    return e
end
local function hunt(e, s, dt)
    local d = dist(e.pos, hero.pos)
    s.blow -= dt
    s.think -= dt
    if s.think <= 0 then
        s.think = 0.3
        e:go_to(hero, { speed = s.speed, near = B.enemy.reach * 0.8, turn = 420, accel = 9 })
        e:look(hero)
    end
    if d < B.enemy.reach and s.blow <= 0 and not me.dead then
        s.blow = B.enemy.every
        e:play("strike")
        go(function()
            wait(0.28)
            if not e.alive or health.of(e).dead or dist(e.pos, hero.pos) > B.enemy.reach * 1.2 then return end
            health.hurt(hero, B.enemy.damage, { by = e, dir = vector.normalize(flat(hero.pos - e.pos)), push = 4 })
        end)
    end
end

-- The gun ---------------------------------------------------------------------
-- Rays do not hit characters, so the nearest one along the line is looked for here
local function first_on(from, dir, max)
    local best, far = nil, max
    for _, e in world:all("enemy") do
        if health.of(e).dead then continue end
        local to = flat(e.pos - from)
        local along = vector.dot(to, dir)
        if along < 0 or along > far then continue end
        if vector.magnitude(to - dir * along) < 0.42 then
            best, far = e, along
        end
    end
    return best, far
end
local function shoot()
    local spread = B.gun.spread * (0.4 + heat)
    local dir = dir_of(hero.yaw + rand(-spread, spread))
    local from = v3(hero.pos.x, hero.pos.y + 1.25, hero.pos.z) + dir * 0.75
    local wall = world:ray(from - dir * 0.6, dir, B.gun.range)
    local max = if wall then wall.dist - 0.6 else B.gun.range
    local e, far = first_on(from, dir, max)
    local to = from + dir * far
    if e then
        health.hurt(e, B.gun.damage, { by = hero, pos = to, dir = dir, push = B.gun.push, kind = "bullet" })
        fx:burst({ kind = "chunks", pos = to, count = 6, vel = dir * 3, spread = 2, size = 0.03, life = 0.5 })
        hit = 0.12
    elseif wall then
        fx:burst({ kind = "sparks", pos = to, count = 9, vel = wall.normal * 2.5,
            spread = 2.5, size = 0.008, life = 0.3,
            gravity = 8, color = { 8, 4, 1.4, 1 } })
        if wall.entity then health.hurt(wall.entity, B.gun.damage, { by = hero, pos = to, dir = dir }) end
    end
    -- Tracer, flash and noise
    fx:bolt({ from = from, to = to, color = { 6, 3.6, 1.6, 1 }, width = 0.018, life = 0.06, jag = 0, light = 0 })
    fx:burst({ kind = "sparks", pos = from, count = 5, vel = dir * 6, spread = 1.5, size = 0.01, life = 0.1,
        color = { 12, 6, 2, 1 } })
    gun:light({ color = { 1, 0.6, 0.3 }, power = 30, radius = 0.1, range = 9 })
    audio:play("shot", { pos = from, vol = 0.45, pitch = rand(0.94, 1.06) })
    cam:shake(0.06)
    me.view:kick(0.3, rand(-0.2, 0.2))
    input:rumble(0.1, 0.35, 0.08)
    heat = math.min(heat + 0.14, 1)
end
local function fire(dt)
    cool -= dt
    hit -= dt
    heat = damp(heat, 0, 2.5, dt)
    gun.power = damp(gun.power, 0, 22, dt)
    if me.dead or me.still or cool > 0 or not input:down("attack") then return end
    cool = B.gun.every
    shoot()
end

-- What happens ----------------------------------------------------------------
local function drop(pos)
    local p = { pickup = { heal = 25, reach = 0.9, pull = 2.6, sound = "coin", color = v3(1, 0.3, 0.25) } }
    world:spawn({ model = "crystal", pos = pos + UP * 0.6, scale = 0.45, glow = 1.6, parts = p,
        light = { color = { 1, 0.25, 0.18 }, power = 3, radius = 0.1, range = 5 } })
end
local function blast(e)
    local pos = e.pos + UP * 0.6
    e:remove()
    audio:play("boom", { pos = pos })
    cam:shake(0.8)
    fx:burst({ kind = "flames", pos = pos, count = 60, vel = UP * 4, spread = 6, size = 0.4, grow = 2, life = 0.5,
        color = { 5, 2.2, 0.6, 1 } })
    fx:burst({ kind = "sparks", pos = pos, count = 90, vel = UP * 5, spread = 8, size = 0.02, life = 1.1, gravity = 9,
        color = { 9, 4, 1, 1 } })
    fx:burst({ kind = "dust", pos = pos, count = 30, vel = UP * 2, spread = 3, size = 0.6, grow = 3, life = 1.8,
        color = { 0.05, 0.045, 0.04, 0.6 } })
    fx:ring({ pos = v3(pos.x, 0.05, pos.z), from = 0.5, to = B.barrel.radius, width = 0.3, life = 0.35,
        color = { 4, 1.6, 0.5, 1 } })
    health.near(pos, B.barrel.radius, B.barrel.damage, { push = 9 })
end

local game
game = phase.new({
    ready = {
        secs = 1.5,
        next = "wave",
        start = function() board.banner("TITLE", 1.5, { small = `Hold out for {#B.waves.count} waves` }) end,
    },
    wave = {
        start = function()
            number += 1
            wave = spawn.wave({
                what = enemy,
                count = B.waves.count[number],
                together = B.waves.together[number],
                every = 0.5,
                at = "gate",
                radius = 1.6,
            })
            board.banner(`Wave {number}`, 1.6)
        end,
        tick = function(g)
            if wave.done then g:go(if number == #B.waves.count then "over" else "pause", true) end
        end,
    },
    pause = {
        secs = B.waves.pause,
        next = "wave",
        start = function()
            audio:play("win", { vol = 0.6 })
            health.heal(hero, 20)
        end,
        draw = function(g) board.note(`Next wave in {math.ceil(g.left)}`, 0.2) end,
    },
    over = {
        still = true,
        start = function(_, won)
            wave:stop()
            record = score.best("points", score.get("points"))
            audio:play(if won then "win" else "lose")
            board.banner(if won then "Morning" else "Beaten", 2.5)
        end,
        tick = function(g)
            if g.t > 1.2 and input:pressed("use") then again() end
        end,
        draw = function(g)
            if g.t < 1.5 then return end
            board.list({
                { "Points", score.get("points"), mark = record },
                { "Best", score.record("points") },
                { "Wave", `{number} of {#B.waves.count}` },
            })
            board.press("use", "Play again")
        end,
    },
}, "ready")

on("died", function(ev)
    local e = ev.who
    if e == hero then
        hero:play("fall", { hold = true })
        game:go("over", false)
    elseif enemies[e] then
        enemies[e] = nil
        score.add("points", 10 * number)
        e:halt()
        e:play("fall", { hold = true })
        e.hurtable, e.solid = false, false
        audio:play("hit", { pos = ev.pos })
        if rand() < 0.14 then drop(e.pos) end
        go(function()
            wait(1.2)
            tween(1.0, function(k) if e.alive then e.dissolve = k end end)
            wait(1.0)
            if e.alive then e:remove() end
        end)
    elseif table.find(e.tags, "barrel") then
        -- A moment later, so that a row of barrels goes off one after the other
        go(function()
            wait(0.12)
            if e.alive then blast(e) end
        end)
    end
end)
on("hurt", function(ev)
    if ev.who == hero then
        audio:play("hurt", { pos = hero.pos })
        cam:shake(0.35)
        input:rumble(0.7, 0.3, 0.18)
    end
end)

function start()
    hero:overlay("arms", "aim")
    audio:loop("wind", "wind", 0.3, 2)
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    -- In the order of the world, a table of entities has none: only so a recording plays the same again
    for _, e in world:all("enemy") do
        if enemies[e] then hunt(e, enemies[e], dt) end
    end
    fire(dt)
end
function draw()
    board.bar(health.of(hero).k, { at = "bottom left", text = "Health", low = 0.35 })
    board.count(score.get("points"), { at = "top right", icon = "star" })
    if game.name ~= "over" then
        board.keys({ { "move", "Walk" }, { "look", "Aim" }, { "attack", "Shoot" }, { "dodge", "Dash" } }, { secs = 14 })
    end
    if game.name == "wave" then
        board.count(wave.left + wave.alive, { at = "top left", text = `left in wave {number}`, key = "left" })
    end
    -- Crosshair where the shot would go
    if me.aim and not me.still then
        local x, y = ui:project(me.aim)
        local r = 9 + 14 * heat
        local c = if hit > 0 then { 1, 0.35, 0.25, 1 } else { 1, 1, 1, 0.8 }
        ui:ring(x, y, r, 2, 1, c)
        ui:rect(x - 2, y - 2, 4, 4, c, 2)
    end
end
