-- Weltenflug: Die Kamera fliegt durchs Tal, im Dorf laufen die Leute ihrer Wege. Teile in weltenflug/.
local crowd, story = require("skald/crowd"), require("skald/story")
local leute, mensch, riesen = require("weltenflug/leute"), require("weltenflug/mensch"), require("weltenflug/riesen")
local haeuser, himmel = require("weltenflug/haeuser"), require("weltenflug/himmel")

function start()
    world.fade = 0
    leute()
    riesen()
    haeuser.start()
    himmel.start()
    audio:loop("wind", "wind", 0.5, 2)
    if store.standbild then
        world.fade = 1
        return
    end
    go(function() fade_to(1, 1.8) end)
    local musik = false
    while true do
        musik = not musik
        audio:loop(if musik then "flug_a" else "flug_b", "musik_flug", 0.8, 0.3)
        story.play("flug")
        audio:loop(if musik then "flug_a" else "flug_b", "musik_flug", 0, 1)
        fade_to(0, 1.5)
        fade_to(1, 1.5)
    end
end

function tick(dt)
    crowd.update(dt)
    himmel.tick(dt)
    story.update(time.real_dt)
    haeuser.tick()
    mensch.tick()
end

function draw() story.draw() end
