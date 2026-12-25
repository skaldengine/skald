-- Belongs to scenes/start.toml. The words are in dialogue/wren.talk, what is true in facts.toml, the quest in
-- quests/stone.toml, the cutscene in cutscenes/kindle.toml. This script brings them together.
local player = require("skald/player")
local dialogue = require("skald/dialogue")
local story = require("skald/story")
local quests = require("skald/quests")
local journal = require("skald/journal")
local parts = require("skald/parts")
local bag = require("skald/bag")
local board = require("skald/board")
local save = require("skald/save")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
require("skald/hud") -- quest, messages and compass

local hero, wren, crystal = world:find("hero"), world:find("wren"), world:find("crystal")
local home = crystal.pos
local me = player.new(hero, {
    kind = "third",
    -- A walk, and a run with the sprint key. Low values of accel and stop show the weight of the body
    move = { speed = 2.2, sprint = 2.4, jump = 5.4, accel = 16, stop = 20 },
    view = { dist = 3.6, pitch = 8 },
})

function save.place() return "The stone circle" end

-- Talking and lighting are both "use" --------------------------------------------
parts.add(wren, "use", {
    text = "Talk",
    offset = UP * 1.5,
    reach = 2.2,
    run = function() dialogue.start("wren") end,
})
local function kindle()
    crystal.visible = true
    story.play("kindle")
    facts.stone.lit = true
    save.auto()
end
local function offer()
    if quests.state("stone", "kindle") ~= "active" or parts.of(crystal, "use") then return end
    local run = function() go(kindle) end
    parts.add(crystal, "use", { text = "Hold up the splinters", reach = 2.4, once = true, run = run })
end
on("item", offer)
on("quest_step", function(ev)
    offer()
    if ev.state == "done" then save.auto() end
end)
-- Before anybody asked for them the splinters are only stones
local function show(on)
    for _, e in world:all("splinter") do
        e.visible = on
        if not on then continue end
        parts.add(e, "pickup", { item = "splinter", reach = 1.1, spin = 40, sound = "coin", color = v3(0.2, 0.8, 1) })
    end
end
on("promised", function() show(true) end)
on("kindled", function() audio:play("win", { pos = crystal.pos, vol = 0.8 }) end)

function start()
    audio:loop("wind", "wind", 0.35, 2)
    if quests.state("stone") ~= "active" then show(false) end
    offer()
    -- After loading everything stands where it was, there is nothing left to do here
    if world.restored then
        if quests.state("stone") == "active" then show(true) end
        return
    end
    world.fade = 0
    go(function() fade_to(1, 1.6) end)
end

-- The pause key, also while somebody talks or the cutscene runs. Then there is nothing to save or to load
menu.on_pause(function()
    if dialogue.active or story.active then return { note = CREDIT } end
    local latest = save.latest()
    local items = { { "Resume", "back" }, { "Save", function() save.write("slot1") end } }
    if latest then table.insert(items, { "Load the last save", function() save.load(latest.slot) end }) end
    table.insert(items, { "Start again", function() save.fresh("start") end })
    table.insert(items, { "Settings", "settings" })
    table.insert(items, { "Quit", "quit" })
    return { items = items, note = CREDIT }
end)

local k = if facts.stone.lit then 1 else 0
function tick(dt)
    story.update(time.real_dt)
    me.active = not (dialogue.active or story.active)
    if me.active and input:pressed("journal") then journal.open() end
    -- Wren looks up when somebody comes near
    wren:look(if dist(hero.pos, wren.pos) < 7 then hero else if facts.stone.lit then crystal else nil)
    -- Dark it lies crooked, lit it floats, and the night comes a little closer
    if not story.active then
        k = damp(k, if facts.stone.lit then 1 else 0, 1.5, dt)
        crystal.pos = home - UP * 0.42 * (1 - k) + UP * 0.07 * math.sin(time.now * 1.4) * k
        crystal:rotate(time.now * 22 * k, 24 * (1 - k), 0)
        if k > 0.01 then
            crystal.glow, crystal.power = 0.05 + 2.4 * k + 0.4 * math.sin(time.now * 2.2) * k, 30 * k
        end
    end
end
function draw()
    story.draw()
    if not me.active then return end
    board.keys({
        { "move", "Walk" }, { "look", "Look around" }, { "sprint", "Run" }, { "jump", "Jump" },
        { "journal", "Journal" }, { "pause", "Menu, save" },
    }, { secs = 16 })
end
