-- Belongs to scenes/start.toml: the hero and his sword, crystals that follow him, the stone circle, the screen.
-- What a slime does is in scripts/components/slime.luau.
local topdown = require("skald/topdown")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local HEARTS = 5

local who, shrine, king = world:find("hero"), world:find("shrine"), world:find("king")
-- Every number of the movement can be changed here: skald docs 2d
local hero = topdown.new(who, { speed = 5.2 })
local hearts, safe, blow = HEARTS, 0, 0
local carried, placed, awake = {}, {}, 0 -- crystals, and how many have reached their socket
local trail = {}
local state, clock = "play", 0 -- play, dead, won

local function again() world:load("start") end

local function sparks(at, count, color, speed)
    fx:burst({ kind = "sparks", pos = at, count = count, spread = speed or 3, size = 0.05, life = 0.6,
        drag = 3, color = color })
end
local function leaves(at, color)
    fx:burst({ kind = "dust", pos = at + v2(0, 0.3), count = 9, spread = 2.2, size = 0.09,
        life = 0.5, drag = 3, color = color })
end

hero:on("roll", function()
    leaves(who.pos, { 0.7, 0.6, 0.45, 0.6 })
    audio:play("jump", { vol = 0.35, pitch = 1.3 })
end)

local function hurt(from)
    if safe > 0 or hero.safe or state ~= "play" then return end
    hearts, safe = hearts - 1, 1
    local away = who.pos - from
    who.vel = away / math.max(vector.magnitude(away), 0.1) * 9
    who:flash({ 1, 0.3, 0.3 }, 0.25)
    cam:shake(0.3)
    audio:play("hurt", { vol = 0.7 })
    if hearts > 0 then return end
    state = "dead"
    go(function()
        tween(0.6, function(k) who.dissolve = k end)
        tween(0.5, function(k) world.fade = 1 - k end)
        again()
    end)
end
on("stung", function(ev) hurt(ev.from) end)

-- The sword reaches 1.7 m to the front and a little to the sides
local function reached(at, more)
    local way = at - who.pos
    local far = vector.magnitude(way)
    return far < 1.7 + more and (far < 0.7 + more or vector.dot(way / far, hero.dir) > 0.25)
end
local function strike()
    blow = 0.32
    hero:hold(0.2, "slash")
    who.vel = hero.dir * 3
    audio:play("jump", { vol = 0.3, pitch = 1.8 })
    for _, slime in world:components("slime") do
        local e = slime.object
        if slime.hp > 0 and reached(e.pos, if slime.king then 1 else 0.2) then
            cam:shake(0.12)
            audio:play("hurt", { vol = 0.4, pitch = 1.7 })
            if slime:hit(who.pos) and slime.king then
                world:spawn({ prefab = "crystal", pos = e.pos })
                audio:play("win", { vol = 0.5 })
            end
        end
    end
    for _, e in world:all("cut") do
        if reached(e.pos, 0) then
            if table.find(e.tags, "pot") then
                sparks(e.pos + v2(0, 0.4), 20, { 0.9, 0.5, 0.3, 1 })
                if rand() < 0.5 and hearts < HEARTS then
                    hearts += 1
                    sparks(e.pos + v2(0, 0.6), 20, { 3, 0.6, 0.9, 1 }, 2)
                end
                audio:play("coin", { vol = 0.4, pitch = 0.6 })
            else
                leaves(e.pos, { 0.35, 0.6, 0.25, 0.9 })
            end
            e:remove()
        end
    end
end

on("touch", function(ev)
    if ev.by ~= who or not table.find(ev.who.tags, "crystal") or table.find(carried, ev.who) then return end
    ev.who:collider(false)
    table.insert(carried, ev.who)
    sparks(ev.who.pos + v2(0, 0.6), 30, { 0.6, 2.2, 2.8, 1 })
    audio:play("coin", { pitch = 1 + 0.15 * #carried })
end)

local function won()
    state = "won"
    audio:play("win")
    cam:shake(0.3)
    go(function()
        for i = 1, 6 do
            sparks(shrine.pos + v2(rand(-2.4, 2.4), rand(-1.2, 1.4)), 40, { 0.6 + i * 0.3, 2.2, 2.8 - i * 0.3, 1 }, 5)
            wait(0.12)
        end
        emit("won", { secs = clock, hearts = hearts })
    end)
end

-- Crystals follow the hero. On the stone circle each flies into its socket
local function crystals(dt)
    if #trail == 0 or vector.magnitude(trail[1] - who.pos) > 0.15 then
        table.insert(trail, 1, who.pos)
        trail[60] = nil
    end
    local near = vector.magnitude(who.pos - shrine.pos) < 3.4
    for i = #carried, 1, -1 do
        local e = carried[i]
        if near and state == "play" then
            table.remove(carried, i)
            table.insert(placed, e)
            local a = math.pi / 2 + #placed * math.pi * 2 / 3
            local from, to = e.pos, shrine.pos + v2(math.cos(a) * 2.25, -math.sin(a) * 1.28 + 0.1)
            go(function()
                tween(0.7, function(k) e.pos = lerp(from, to, smooth(k)) + v2(0, math.sin(k * math.pi) * 1.2) end)
                sparks(to + v2(0, 0.5), 24, { 0.6, 2.2, 2.8, 1 })
                audio:play("coin", { pitch = 0.7 })
                shrine.glow += 0.6
                shrine:light({ power = shrine:light({}).power + 0.9 })
                awake += 1
                if awake == 3 then won() end
            end)
        else
            local at = trail[math.min(3 + i * 6, #trail)] or who.pos
            e.pos = damp(e.pos, at + v2(0, 0.35 + math.sin(time.now * 3 + i) * 0.12), 8, dt)
        end
    end
end

function start()
    audio:loop("wind", "wind", 0.15)
    world.fade = 0
    go(function() tween(1, function(k) world.fade = k end) end)
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    safe, blow = math.max(safe - dt, 0), math.max(blow - dt, 0)
    who.alpha = if safe > 0 and state == "play" and safe * 12 % 2 < 1 then 0.45 else 1
    if state == "play" then
        clock += dt
        if input:pressed("attack") and blow == 0 and hero.state ~= "roll" then strike() end
    end
    hero:step(dt, if state == "play" then nil else { x = 0, y = 0 })
    crystals(dt)
    if state == "won" and input:pressed("use") then again() end
end

local function heart(x, y, full)
    local c = if full then { 1, 0.32, 0.36, 1 } else { 0.25, 0.22, 0.35, 0.8 }
    for _, r in { { 0, 1, 2, 2 }, { 3, 1, 2, 2 }, { 0, 2, 5, 1 }, { 1, 3, 3, 1 }, { 2, 4, 1, 1 } } do
        ui:rect(x + r[1] * 6, y + r[2] * 6, r[3] * 6, r[4] * 6, c)
    end
    if full then ui:rect(x + 6, y + 6, 6, 6, { 1, 0.8, 0.8, 1 }) end
end
function draw()
    local w = ui.width
    for i = 1, HEARTS do
        heart(48 + (i - 1) * 42, 40, i <= hearts)
    end
    local k = clamp(1 - math.abs(time.now - 2.4) / 1.6, 0, 1)
    ui:text(w / 2, 320, "TITLE", { size = 84, align = 0.5, spacing = 10, color = { 1, 0.95, 0.85, smooth(k) } })
    local hint = smooth(clamp((9 - time.now) / 2, 0, 1)) * smooth(clamp(time.now - 3.5, 0, 1))
    local text = "Bring three crystals to the stone circle"
    ui:text(w / 2, 940, text, { size = 30, align = 0.5, color = { 1, 0.95, 0.85, hint * 0.9 } })
    board.keys({ { "move", "Walk" }, { "attack", "Strike" }, { "dodge", "Roll" } }, { secs = 14 })
    local boss = king and king.alive and king:get("slime")
    if boss and boss.hp > 0 and vector.magnitude(king.pos - who.pos) < 9 then
        ui:rect(w / 2 - 304, 56, 608, 20, { 0.08, 0.05, 0.14, 0.8 })
        ui:rect(w / 2 - 300, 60, 600 * boss.hp / boss.full, 12, { 0.95, 0.45, 0.85, 1 })
    end
    if state == "won" then
        ui:text(w / 2, 300, "The circle is awake", { size = 64, align = 0.5, spacing = 6, color = { 0.9, 1, 1, 1 } })
        local s = math.floor(clock)
        local line = `{s // 60}:{string.format("%02d", s % 60)}   {hearts} hearts left`
        ui:text(w / 2, 372, line, { size = 30, align = 0.5, color = { 0.8, 0.95, 1, 0.9 } })
        board.press("use", "Play again")
    end
end
