-- Belongs to scenes/start.toml: the title, a new or a continued game, defeat, the fight at the end, the screen.
-- The rest: wanderer.luau (the hero), foes.luau, warden.luau, things.luau (statues, relics, doors), rooms.luau (the
-- camera), chart.luau (the map). The rooms are in rooms.toml, numbers of the fight in balance.toml.
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local save = require("skald/save")
local show = require("show")
local rooms = require("rooms")
local wanderer = require("wanderer")
local foes = require("foes")
local warden = require("warden")
local things = require("things")
local chart = require("chart")
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local who = wanderer.who
local first = who.pos -- where a new game begins
local mode = "title" -- title, play, won

-- Everything that a saved game has to know
local function fresh()
    return { relics = {}, taken = {}, seen = {}, hearts = 0, boss = false, secs = 0, falls = 0 }
end
local function new_game()
    save.fresh("start") -- loads the scene again, start() then finds a run
    store.run = fresh()
    store.playing = true
end
local function home()
    store.playing = false
    world:load("start")
end

local shown -- the room whose name was shown last: resting enters it once more
rooms.on_enter(function(r)
    if mode == "play" and r ~= shown then board.banner(r.name, 2) end
    shown = r
end)

-- At the last statue, with all hearts. What was found stays found
local function wake()
    warden.reset()
    things.doors(true, store.run.boss)
    wanderer.heal()
    wanderer.place(things.wake(first))
    rooms.enter(rooms.at(who.pos))
    who.dissolve, wanderer.state = 0, "play"
end
wanderer.on_fallen(function()
    store.run.falls += 1
    show.sound("lose", 0.6)
    go(function()
        tween(0.8, function(k) who.dissolve = k end)
        tween(0.4, function(k) world.fade = 1 - k end)
        wake()
        tween(0.5, function(k) world.fade = k end)
    end)
end)

function start()
    -- All that counts is in store.run. After loading, the scene begins as its file says and not as it was then
    if world.restored then return world:load("start") end
    audio:loop("wind", "wind", 0.2)
    if store.playing then
        mode = "play"
        things.setup()
        wanderer.learn()
        wake()
        world.fade = 0
        go(function() tween(0.8, function(k) world.fade = k end) end)
        return
    end
    store.run, wanderer.state = fresh(), "still"
    things.setup()
    warden.reset()
    rooms.enter(rooms.at(first))
    local items = { { "New game", new_game } }
    if save.exists("run") then table.insert(items, 1, { "Continue", function() save.load("run") end }) end
    table.insert(items, { "Settings", "settings" })
    table.insert(items, { "Quit", "quit" })
    menu.title({ title = "TITLE", sub = "The way down is the way out", items = items })
end

-- Rooms, relics, hearts and the warden, all of it
local function percent()
    local n, all = chart.seen() + store.run.hearts, #rooms.all + things.total + 4
    for _ in store.run.relics do
        n += 1
    end
    if store.run.boss then n += 1 end
    return math.floor(n / all * 100 + 0.5)
end
local function won()
    mode, wanderer.state = "won", "still"
    show.sound("win", 0.8)
    for i = 1, 5 do
        show.sparks(who.pos + v2(rand(-1.5, 1.5), i * 0.6), 30, show.blue, 5)
    end
    emit("won", { secs = store.run.secs, percent = percent(), falls = store.run.falls })
end

local function pause()
    menu.pause({ note = CREDIT, items = {
        { "Resume", "back" },
        { "Back to the last statue", wake },
        { "Settings", "settings" },
        { "To the title", home },
        { "Quit", "quit" },
    } })
end

function tick(dt)
    show.tick(dt)
    wanderer.step(dt)
    if mode == "title" then return end
    foes.step(dt)
    warden.step(dt)
    things.step()
    rooms.step(who.pos)
    chart.tick(dt)
    if mode == "won" then
        if input:pressed("use") then home() end
        return
    end
    store.run.secs += dt
    if input:pressed("pause") then pause() end
    if not (warden.awake or store.run.boss) and wanderer.state == "play" and things.inside(who.pos) then
        things.doors(false, false, 0.35)
        board.banner("The Warden", 2.4)
        warden.wake(function() things.doors(true, true, 0.8) end)
    end
    if things.at_gate() and wanderer.state == "play" then won() end
end

local function hud()
    board.hearts(wanderer.hearts, wanderer.most(), { size = 38 })
    local k = wanderer.charge()
    if k > 0 then ui:ring(66, 112, 13, 4, k, { 1, 0.45, 0.42, 0.9 }) end
    if warden.awake then
        local x = ui.width / 2 - 320
        ui:rect(x - 4, 984, 648, 18, { 0.05, 0.04, 0.08, 0.8 }, 4)
        ui:rect(x, 988, 640 * warden.hp / warden.most, 10, { 1, 0.62, 0.28, 1 }, 2)
    end
    if things.gift then
        local style = { size = 76, align = 0.5, spacing = 8, color = { 1, 0.92, 0.75, 1 } }
        ui:text(ui.width / 2, 330, things.gift.name, style)
        board.press(things.gift.key, things.gift.what, { y = 400 })
    elseif things.near then
        board.press("use", "Rest: heal and save")
    elseif store.run.secs < 14 and next(store.run.relics) == nil then
        board.keys({ { "sides", "Run" }, { "jump", "Jump" }, { "attack", "Strike, also up and down" },
            { "chart", "Map" } })
    end
end
function draw()
    show.draw()
    if mode == "play" then hud() end
    if mode ~= "title" then chart.draw() end
    if mode ~= "won" then return end
    ui:text(ui.width / 2, 300, "You are out", { size = 72, align = 0.5, spacing = 8, color = { 0.92, 0.98, 1, 1 } })
    local s = math.floor(store.run.secs)
    local line = `{s // 60}:{string.format("%02d", s % 60)}   {percent()} percent   {store.run.falls} falls`
    ui:text(ui.width / 2, 384, line, { size = 30, align = 0.5, color = { 0.8, 0.92, 1, 0.9 } })
    board.press("use", "To the title")
end
