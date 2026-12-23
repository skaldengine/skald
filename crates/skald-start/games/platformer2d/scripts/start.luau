-- Belongs to scenes/start.toml: the hero, lights that follow, beetles, thorns, the gate, and what stands on the screen.
local platformer = require("skald/platformer")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local NEED = 8 -- so many lights open the gate

local who = world:find("hero")
local gate = world:find("gate")
local raft = world:find("raft")
-- Every number of the movement can be changed here: skald docs 2d
local hero = platformer.new(who, { jumps = 2, dashes = 1, height = 2.7, speed = 7 })

local total = #world:all("wisp")
local taken = {} -- lights in the order in which they were taken
local trail = {} -- where the hero has been
local safe = who.pos -- last place to come back to
local state = "play" -- play, hurt, done
local falls, clock = 0, 0
local hint = { text = "", key = nil, k = 0 }

local function again() world:load("start") end

local function dust(at, count, spread)
    fx:burst({
        kind = "staub",
        pos = at,
        count = count,
        area = v3(0.35, 0.05, 0),
        vel = v2(0, 0.7),
        spread = spread,
        size = 0.10,
        life = 0.5,
        drag = 3,
        color = { 0.35, 0.55, 0.50, 0.5 },
    })
end
local function sparks(at, count, color, speed)
    fx:burst({ kind = "funke", pos = at, count = count, spread = speed or 4, size = 0.035, life = 0.8, gravity = 2,
        drag = 2, color = color })
end

hero:on("jump", function()
    dust(who.pos, 8, 1)
    audio:play("jump", { vol = 0.5 })
end)
hero:on("air_jump", function()
    sparks(who.pos, 14, { 2.4, 1.5, 0.6, 1 }, 2)
    audio:play("jump", { vol = 0.4, pitch = 1.25 })
end)
hero:on("wall_jump", function()
    dust(who.pos + v2(0, 0.4), 8, 1.4)
    audio:play("jump", { vol = 0.5, pitch = 1.1 })
end)
hero:on("dash", function()
    sparks(who.pos + v2(0, 0.6), 18, { 2.8, 1.5, 0.5, 1 }, 2.5)
    cam:shake(0.10)
end)
hero:on("land", function(speed)
    dust(who.pos, math.floor(speed), 1.5)
    if speed > 5 then audio:play("land", { vol = clamp(speed / 22, 0.1, 0.6) }) end
end)

-- Back to the last safe place
local function hurt()
    if state ~= "play" then return end
    state = "hurt"
    falls += 1
    audio:play("hurt", { vol = 0.7 })
    cam:shake(0.4)
    who:flash({ 1, 0.4, 0.4 }, 0.3)
    who.vel = v2(0, 0)
    who:collider(false)
    sparks(who.pos + v2(0, 0.6), 40, { 3, 1.6, 0.7, 1 }, 5)
    go(function()
        tween(0.35, function(k) who.dissolve = k end)
        tween(0.25, function(k) world.fade = 1 - k end)
        who:teleport(safe)
        who:collider(true)
        who.dissolve = 0
        canvas:jump()
        trail = {}
        wait(0.1)
        state = "play"
        tween(0.3, function(k) world.fade = k end)
    end)
end

local function take(e)
    if table.find(taken, e) then return end
    e:collider(false)
    table.insert(taken, e)
    sparks(e.pos, 30, { 0.9, 2.6, 1.6, 1 }, 3.5)
    audio:play("coin", { pitch = 0.9 + 0.05 * #taken })
    who:squash(1.15, 0.9)
end

-- A blow from above or a dash finishes a beetle, anything else hurts
local function meet(e)
    local above = who.vel.y < -1 and who.pos.y > e.pos.y + 0.35
    if hero.state ~= "dash" and not above then return hurt() end
    e:collider(false)
    e:flash()
    sparks(e.pos + v2(0, 0.4), 30, { 3, 1.0, 0.6, 1 }, 5)
    audio:play("hurt", { vol = 0.4, pitch = 1.6 })
    cam:shake(0.2)
    if above then
        who.vel = v2(who.vel.x, hero:jump_speed(1.8))
        hero.left = 1
    end
    go(function()
        tween(0.5, function(k) e.dissolve = k end)
        e:remove()
    end)
end

-- The lights fly into the runes
local function open()
    state = "done"
    who.vel = v2(0, who.vel.y)
    go(function()
        for i, e in taken do
            local from, a = e.pos, math.pi * (i - 0.5) / #taken
            local to = gate.pos + v2(-math.cos(a) * 1.23, 2.4 + math.sin(a) * 1.23)
            go(function()
                tween(0.9, function(k) e.pos = lerp(from, to, smooth(k)) + v2(0, math.sin(k * math.pi) * 1.2) end)
                sparks(to, 16, { 0.8, 2.6, 2.2, 1 }, 2)
                e.visible = false
                gate.glow += 2.2 / #taken
                gate:light({ power = gate:light({}).power + 3.5 / #taken })
            end)
            wait(0.12)
        end
        wait(1.1)
        audio:play("win")
        cam:shake(0.3)
        for i = 1, 5 do
            sparks(gate.pos + v2(rand(-1, 1), 1 + rand() * 2), 40, { 0.8 + i * 0.3, 2.6, 2.2 - i * 0.2, 1 }, 5)
        end
        emit("won", { secs = clock, lights = #taken, falls = falls })
    end)
end

on("touch", function(ev)
    if ev.by ~= who then return end
    if table.find(ev.who.tags, "wisp") then take(ev.who) end
    if table.find(ev.who.tags, "thorns") then hurt() end
end)
on("crushed", function(ev)
    if ev.who == who then hurt() end
end)
on("splash", function(ev)
    if ev.speed > 2 then sparks(ev.pos, 24, { 0.5, 1.2, 1.4, 1 }, 3) end
end)

local function lead(dt)
    -- Lights move along the way the hero took, each a little further back
    local mid = who.pos + v2(0, 0.9)
    if #trail == 0 or vector.magnitude(trail[1] - mid) > 0.12 then
        table.insert(trail, 1, mid)
        trail[160] = nil
    end
    for i, e in taken do
        if e.visible then
            local at = trail[math.min(4 + i * 5, #trail)] or mid
            local t = time.now * 1.7 + i * 1.9
            e.pos = damp(e.pos, at + v2(math.sin(t) * 0.22, math.cos(t * 1.3) * 0.18), 9, dt)
        end
    end
end
local function beetles(dt)
    for _, e in world:all("beetle") do
        local dir = e.flip and -1 or 1
        local front = e.pos + v2(dir * 0.75, 0.3)
        if e.wall ~= 0 or not world:ray(front, v2(0, -1), 0.8) then
            e.flip = not e.flip
            dir = -dir
        end
        e.vel = v2(dir * 1.3, e.vel.y)
        if state == "play" and e:meets(who) then meet(e) end
    end
end
-- Firm ground to all sides and nothing dangerous near: a good place to come back to
local function is_safe()
    if not who.grounded or who.ground or state ~= "play" then return false end
    for _, x in { -0.9, 0.9 } do
        if not world:ray(who.pos + v2(x, 0.3), v2(0, -1), 0.9) then return false end
    end
    return #canvas:within(who.pos, v2(4, 2), "beetle") == 0 and #canvas:within(who.pos, v2(2, 2), "thorns") == 0
end
-- Hints where they are needed, some with a key
local function hints()
    local x, text, key = who.pos.x, "", nil
    if x < 9 then
        text = `Follow the lights. {NEED} of them open the gate at the end`
    elseif x > 49 and x < 72 then
        text = "Dive: under the rock is a way"
    elseif x > 72 and x < 80 and who.pos.y < 17 then
        text, key = "Jump from wall to wall", "jump"
    elseif x > 99 and x < 104 then
        text, key = "Dash over the gap, or through a beetle", "dodge"
    elseif x > 110 and #taken < NEED and state == "play" then
        text = `The gate needs {NEED} lights`
    end
    return text, key
end

function start()
    audio:loop("wind", "wind", 0.25)
    world.fade = 0
    go(function() tween(1.2, function(k) world.fade = k end) end)
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    clock += if state == "play" then dt else 0
    raft.pos = v2(92.9 - math.cos(time.now * 0.65) * 4.2, 17.4 + math.sin(time.now * 1.3) * 0.15)
    hero:step(dt, if state == "play" then nil else { x = 0, y = 0 })
    lead(dt)
    beetles(dt)
    if is_safe() then safe = who.pos end
    if who.pos.y < -2 then hurt() end
    if state == "play" and #taken >= NEED and math.abs(who.pos.x - gate.pos.x) < 1 and who.grounded then open() end
    local text, key = hints()
    hint.k = clamp(hint.k + (if text == hint.text and text ~= "" then dt else -dt) * 3, 0, 1)
    if hint.k == 0 then hint.text, hint.key = text, key end
end

function draw()
    local w = ui.width
    if world.fade > 0 then
        local k = clamp(1 - math.abs(time.now - 2.6) / 1.6, 0, 1)
        ui:text(w / 2, 330, "TITLE", { size = 84, align = 0.5, spacing = 10, color = { 0.92, 1, 0.95, smooth(k) } })
        if state ~= "done" and hint.text ~= "" then board.press(hint.key, hint.text, { a = hint.k * 0.9, y = 930 }) end
        board.keys({ { "sides", "Run" }, { "jump", "Jump, in the air once more" }, { "dodge", "Dash" } }, { secs = 14 })
        for i = 1, total do
            local on = i <= #taken
            local x = 60 + (i - 1) * 30
            ui:ring(x, 60, 9, 2, 1, { 0.5, 0.9, 0.8, if i <= NEED then 0.55 else 0.25 })
            if on then ui:rect(x - 6, 54, 12, 12, { 0.7, 1, 0.85, 0.95 }, 6) end
        end
    end
    if state == "done" and gate.glow > 2 then
        ui:text(w / 2, 300, "The gate is open", { size = 64, align = 0.5, spacing = 6, color = { 0.92, 1, 0.95, 1 } })
        local s = math.floor(clock)
        local line = `{s // 60}:{string.format("%02d", s % 60)}   {#taken} of {total} lights   {falls} falls`
        ui:text(w / 2, 360, line, { size = 30, align = 0.5, color = { 0.8, 1, 0.9, 0.9 } })
        board.press("use", "Play again")
        if input:pressed("use") then again() end
    end
end

