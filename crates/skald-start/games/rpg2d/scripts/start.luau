-- Belongs to scenes/start.toml: the title, a new or a continued game, and the evening in the village.
-- The rest: hero.luau, people.luau (conversations), goose.luau, lights.luau (the great lamp), places.luau (ways,
-- defeat, saving), screen.luau. Below the hill: vault.luau, foes.luau, collector.luau.
local menu = require("skald/menu")
local save = require("skald/save")
local hero = require("hero")
local places = require("places")
local people = require("people")
local goose = require("goose")
local lights = require("lights")
local screen = require("screen")

-- The collector has a table by the well, if somebody offered him one
local function clerk()
    if not facts.collector.hired then return end
    world:spawn({ sprite = "desk", pos = v2(15.9, 13.9), body = { size = { 2.3, 0.8 } } })
    local e = world:spawn({
        name = "collector",
        sprite = { image = "collector", glow = 1.3 },
        pos = v2(15.9, 14.8),
        body = { size = { 1.6, 0.5 } },
    })
    people.talk(e, "Talk", "collector/desk", nil, 3.9)
end

function start()
    -- All that counts is in store. After loading, the scene begins as its file says and not as it was then
    if world.restored then return world:load("start") end
    audio:loop("wind", "wind", 0.18)
    lights.start()
    if store.playing then
        lights.offer()
        clerk()
        places.arrive()
        return goose.start()
    end
    world:find("goose").visible = false
    hero.state = "still"
    screen.hud.hidden = true
    canvas.follow = world:find("beacon")
    canvas:jump()
    local items = { { "New game", screen.new_game } }
    local latest = save.latest()
    if latest then table.insert(items, 1, { "Continue", function() save.load(latest.slot) end }) end
    table.insert(items, { "Settings", "settings" })
    table.insert(items, { "Quit", "quit" })
    menu.title({ title = "TITLE", sub = "Somebody has taken the light", items = items })
end

function tick(dt)
    if not store.playing then return hero.step(dt) end
    screen.step(dt)
    hero.step(dt)
    people.step()
    goose.step(dt)
    places.step()
end
function draw()
    if store.playing then screen.draw() end
end
