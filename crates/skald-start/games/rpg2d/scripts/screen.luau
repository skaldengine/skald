-- What is drawn over the game, the pause menu, and the words at the end
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local save = require("skald/save")
local bag = require("skald/bag")
local quests = require("skald/quests")
local journal = require("skald/journal")
local dialogue = require("skald/dialogue")
local hud = require("skald/hud") -- quest, messages, markers
require("skald/level") -- the bar of experience
local hero = require("hero")
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local S = { boss = nil, over = false } -- boss: scripts/collector.luau while he fights

function S.new_game()
    -- What the engine does not know about but this game keeps in store
    save.fresh("start", { "run", "level", "shops" })
    store.run = require("run").fresh()
    store.playing = true
end
local function home()
    store.playing = false
    world:load("start")
end
local function pause()
    local items = { { "Resume", "back" }, { "Bag and quests", function() journal.open("bag") end } }
    if not S.boss then table.insert(items, { "Save", function() save.write("slot1") end }) end
    local latest = save.latest()
    if latest then table.insert(items, { "Load the last save", function() save.load(latest.slot) end }) end
    table.insert(items, { "Settings", "settings" })
    table.insert(items, { "To the title", home })
    table.insert(items, { "Quit", "quit" })
    menu.pause({ items = items, note = CREDIT })
end
function S.step(dt)
    store.run.secs += dt
    if S.over then
        if input:pressed("use") then S.over, hero.state = false, "play" end
        return
    end
    if hero.state ~= "play" or dialogue.active then return end
    if input:pressed("pause") then pause() end
    if input:pressed("journal") then journal.open("quests") end
end

-- The story is over once Marrit has said so. One can go on playing afterwards
function S.finish()
    S.over, hero.state = true, "still"
    audio:play("win", { vol = 0.6 })
    emit("won", { secs = store.run.secs, hearts = store.run.hearts, falls = store.run.falls })
end
on("quest", function(e)
    if e.id ~= "light" or e.state ~= "done" then return end
    go(function()
        while dialogue.active do
            wait(0.1)
        end
        wait(0.6)
        S.finish()
    end)
end)

local function ending()
    local w = ui.width
    ui:rect(0, 0, w, 1080, { 0.02, 0.02, 0.06, 0.55 })
    ui:text(w / 2, 330, "There is light in Tallow", { size = 68, align = 0.5, spacing = 5, color = { 1, 0.9, 0.7, 1 } })
    local s = math.floor(store.run.secs)
    local lines = { `{s // 60}:{string.format("%02d", s % 60)}` }
    table.insert(lines, if store.run.falls == 1 then "1 fall" else `{store.run.falls} falls`)
    table.insert(lines, if facts.goose.home then "the goose is home" else "the goose is still down there")
    if facts.odo.spoons then
        table.insert(lines, "six spoons")
    elseif bag.has("spoon") then
        table.insert(lines, `{bag.count("spoon")} of six spoons`)
    end
    local style = { size = 28, align = 0.5, color = { 0.95, 0.9, 0.85, 0.9 } }
    ui:text(w / 2, 420, table.concat(lines, "   "), style)
    board.press("use", "Stay a while")
end
function S.draw()
    if S.over then return ending() end
    if dialogue.active or menu.is_open() or journal.shown() then return end
    local at = "top right"
    board.hearts(store.run.hearts, hero.most(), { size = 38, at = at })
    board.count(bag.count("coin"), { icon = "coin", at = at })
    board.count(bag.count("potion"), { icon = "flask", at = at, color = { 0.95, 0.35, 0.42, 1 } })
    if S.boss then
        local x = ui.width / 2 - 320
        local style = { size = 26, align = 0.5, spacing = 3, color = { 0.75, 0.95, 1, 1 } }
        ui:text(ui.width / 2, 940, "The Collector", style)
        ui:rect(x - 4, 984, 648, 18, { 0.05, 0.04, 0.08, 0.8 }, 4)
        ui:rect(x, 988, 640 * math.max(S.boss.hp / S.boss.most, 0), 10, { 0.45, 0.85, 1, 1 }, 2)
    elseif store.run.secs < 16 and quests.state("light") == "none" then
        board.keys({ { "move", "Walk" }, { "use", "Talk" }, { "attack", "Strike" }, { "dodge", "Roll" },
            { "drink", "Red bottle" }, { "journal", "Bag and quests" } })
    end
end
S.hud = hud

return S
