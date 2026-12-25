-- Belongs to scenes/start.toml. By day you fell trees, break rocks and pick mushrooms, and build around the fire.
-- At night somebody comes for it. The axe is in axe.luau, building in build.luau, the others in raiders.luau, the
-- numbers in balance.toml.
local player = require("skald/player")
local health = require("skald/health")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")
local parts = require("skald/parts")
local phase = require("skald/phase")
local glyphs = require("skald/glyphs")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local build = require("build") -- scripts/build.luau
local raiders = require("raiders") -- scripts/raiders.luau
local axe = require("axe") -- scripts/axe.luau
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local B = data("balance")
local hero, fire = world:find("hero"), world:find("fire")
local me = player.new(hero, {
    kind = "top",
    view = { dist = 13.5, pitch = 56, fov = 42 },
    move = { speed = 4.4, dash = { speed = 14, wait = 1.2 } },
})
local food, day = 80, 0
local hour, bright = 7, fire.fire
local wave, record = nil, false

score.set("wood", B.wood)
score.set("stone", B.stone)
local function again() world:load("start") end

-- The sky goes to an hour of the day, at most `fast` hours per second and always the shorter way round
local function sky(want, fast, dt)
    local far = (want - hour + 12) % 24 - 12
    hour = (hour + clamp(far, -fast * dt, fast * dt)) % 24
    world.sky.time = hour
end

-- Fire and stomach ------------------------------------------------------------
parts.add(fire, "use", {
    text = "Put wood on",
    reach = 2.3,
    offset = v3(0, 0.9, 0),
    run = function()
        if health.of(fire).k > 0.98 then return board.note("It burns well") end
        if score.get("wood") < B.fire.wood then return board.note("There is no wood left") end
        score.add("wood", -B.fire.wood)
        health.heal(fire, B.fire.gives)
        audio:play("click", { pos = fire.pos, vol = 0.5, pitch = 0.7 })
        fx:burst({ kind = "sparks", pos = fire.pos + UP * 0.6, count = 40, vel = UP * 3, spread = 1.4, size = 0.014,
            life = 1.2, color = { 9, 4, 1, 1 } })
    end,
})
local function live(dt)
    local f, h = health.of(fire), health.of(hero)
    if not f.dead then
        f.hp = math.max(f.hp - B.fire.burns * dt, 0)
        if f.hp == 0 then health.kill(fire) end
    end
    fire.fire = damp(fire.fire, if f.dead then 0 else bright * (0.3 + 0.7 * f.k), 3, dt)
    if h.dead then return end
    food = math.max(food - B.hero.hunger * dt, 0)
    h.hp = math.min(h.hp + (if food > 0 then B.hero.regen else -B.hero.starve) * dt, h.max)
    if h.hp <= 0 then health.kill(hero, nil, "hunger") end
end
-- Every morning mushrooms stand between the trees
local function mushrooms()
    for _ = #world:all("food") + 1, B.mushroom.count do
        for _ = 1, 20 do
            local pos = dir_of(rand(0, 360)) * rand(5, 17)
            if build.at(pos) or #world:near(pos, 1.3, "tree") + #world:near(pos, 1.6, "rock") > 0 then continue end
            world:spawn({ model = "mushroom", pos = pos, scale = rand(0.42, 0.6), rot = { rand(0, 360), 0, 0 },
                tags = { "food" }, parts = { pickup = { spin = 0, float = 0, reach = 0.9, sound = "point" } } })
            break
        end
    end
end
on("picked", function(ev)
    food = math.min(food + B.mushroom.food, 100)
    board.pop(ev.who.pos + UP, `+{B.mushroom.food} food`)
end)

-- Day and night ---------------------------------------------------------------
local game
game = phase.new({
    ready = {
        secs = 2.6,
        next = "day",
        start = function() board.banner("TITLE", 2.6, { small = `Keep the fire burning for {B.nights} nights` }) end,
    },
    day = {
        secs = B.day.secs,
        next = "night",
        start = function()
            day += 1
            mushrooms()
            if day == 1 then return end
            audio:play("win", { vol = 0.5 })
            board.banner(`Day {day}`, 2)
        end,
        tick = function(g, dt) sky(7 + 10.6 * g.t / B.day.secs, 3, dt) end,
        draw = function(g) board.clock(g.left, { at = "top", size = 34, low = 10, digits = 0 }) end,
    },
    night = {
        start = function()
            wave = spawn.wave({
                what = raiders.make,
                count = B.night.count[day],
                together = B.night.together[day],
                every = B.night.every,
                at = "edge",
                radius = 1.2,
            })
            audio:play("lose", { vol = 0.6 })
            board.banner(`Night {day}`, 2, { small = "They are coming for the fire", color = board.style.bad })
        end,
        tick = function(g, dt)
            sky(23.6, 1.1, dt)
            if g.t > B.night.longest then
                wave:stop()
                raiders.leave()
            end
            if wave.done and g.t > 8 then g:go(if day == B.nights then "over" else "day", true) end
        end,
    },
    over = {
        still = true,
        start = function(_, won)
            if wave then wave:stop() end
            build.drop()
            record = score.best("nights", if won then day else day - 1)
            audio:play(if won then "win" else "lose")
            local why = if health.of(fire).dead then "The fire is out" else "Beaten"
            board.banner(if won then "Morning" else why, 2.5)
        end,
        tick = function(g, dt)
            sky(if health.of(fire).dead or me.dead then 23.6 else 7.2, 2.5, dt)
            if g.t > 1.2 and input:pressed("use") then again() end
        end,
        draw = function(g)
            if g.t < 1.5 then return end
            local held = if health.of(fire).dead or me.dead then day - 1 else day
            board.list({
                { "Nights", `{held} of {B.nights}`, mark = record },
                { "Built", #world:all("piece") },
                { "Fire", `{math.ceil(100 * health.of(fire).k)} %` },
            })
            board.press("use", "Play again")
        end,
    },
}, "ready")

on("died", function(ev)
    local e = ev.who
    if e == hero or e == fire then
        if e == hero then hero:play("fall", { hold = true }) end
        if game.name ~= "over" then game:go("over", false) end
    elseif not raiders.fell(e) then
        build.fell(e)
    end
end)
on("hurt", function(ev)
    if ev.who ~= hero then return end
    audio:play("hurt", { pos = hero.pos })
    cam:shake(0.35)
    input:rumble(0.7, 0.3, 0.18)
end)

-- Where a piece would go: under the mouse, with a gamepad one step ahead
local function spot()
    if input.pad or not me.aim then return flat(hero.pos) + dir_of(hero.yaw) * 1.9 end
    -- The aim is at the height of the chest, the squares lie on the ground
    local from, to = cam.pos, me.aim
    return from + (to - from) * (from.y / math.max(from.y - to.y, 0.1))
end
function start()
    audio:loop("wind", "wind", 0.25, 2)
end
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    raiders.tick(dt)
    if game.name == "over" then return end
    live(dt)
    if me.dead then return end
    build.keys()
    build.hold(spot(), hero.pos, input:down("attack"))
    if not build.kind then axe.swing(dt) end
end

-- Costs beside the keys, grey while they are too high
local function offer(p, x)
    local on = build.kind and build.kind.name == p.name
    local a = if on or build.can(p) then 1 else 0.45
    ui:rect(x, 1002, 226, 46, if on then { 0.16, 0.24, 0.12, 0.85 } else { 0.02, 0.025, 0.035, 0.6 * a }, 8)
    glyphs.hint(p.name, p.text, x + 10, 1025, 28, a)
    local cost = if p.wood then tostring(p.wood) elseif p.stone then tostring(p.stone) else ""
    local color = if p.stone then { 0.75, 0.82, 0.9, a } else { 1.0, 0.76, 0.42, a }
    ui:text(x + 214, 1032, cost, { size = 20, align = 1, color = color })
    return x + 236
end
function draw()
    board.count(score.get("wood"), { at = "top left", icon = "dot", text = "wood", key = "wood",
        color = { 1.0, 0.70, 0.36, 1 } })
    board.count(score.get("stone"), { at = "top left", icon = "dot", text = "stone", key = "stone",
        color = { 0.75, 0.82, 0.9, 1 } })
    board.bar(health.of(fire).k, { at = "top right", text = "Fire", low = 0.35 })
    local green = if food < 25 then board.style.bad else { 0.55, 0.85, 0.4, 1 }
    board.bar(food / 100, { at = "bottom left", text = "Food", w = 260, color = green, key = "food" })
    board.bar(health.of(hero).k, { at = "bottom left", text = "Health", w = 260, low = 0.35, key = "health" })
    if game.name == "night" then
        board.count(wave.left + wave.alive, { at = "top right", text = "left tonight", key = "left" })
    end
    if game.name == "over" then return end
    local x = 350
    for _, p in build.pieces do
        x = offer(p, x)
    end
    offer({ name = "clear", text = "Take down" }, x)
    board.keys({
        { "move", "Walk" }, { "look", "Aim" }, { "attack", "Swing the axe, place what you hold" }, { "dodge", "Dash" },
    }, { x = 350, y = 944, secs = 24 })
    -- How whole everything is that has been hit
    for _, e in world:all("piece") do
        local h = health.of(e)
        if not h or h.dead or h.k >= 1 then continue end
        local px, py, seen = ui:project(e.pos + UP * 2)
        if not seen then continue end
        ui:rect(px - 21, py - 3, 42, 6, { 0, 0, 0, 0.6 }, 3)
        ui:rect(px - 20, py - 2, 40 * h.k, 4, { 0.95, 0.75, 0.35, 1 }, 2)
    end
end
