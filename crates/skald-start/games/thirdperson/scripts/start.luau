-- Belongs to scenes/start.toml. The engine calls start(), tick(dt) and draw(). All three are optional.
-- Everything a script can do: skald docs scripting. What skald/player and `parts` are: skald docs building-blocks
local player = require("skald/player")
local parts = require("skald/parts")
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local hero, crystal = world:find("hero"), world:find("crystal")
local home = crystal.pos
local found = false

local function again() world:load("start") end
-- How the figure moves and what the camera does: skald docs skald/move, skald docs skald/view
player.new(hero, {
    kind = "third",
    -- A walk, and a run with the sprint key. Low values of accel and stop show the weight of the body
    move = { speed = 1.9, sprint = 2.75, jump = 5.4, accel = 16, stop = 20 },
    view = { dist = 3.6, pitch = 10 },
})

function start()
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
    board.banner("TITLE", 3, { small = "A crystal floats between the standing stones. Go and touch it" })
end

-- The crystal shows "E Touch" to whoever stands before it
parts.add(crystal, "use", {
    text = "Touch",
    reach = 2.4,
    offset = UP * 0.1,
    run = function()
        store.touched = math.min((store.touched or 0) + 1, 5) -- stays saved
        cam:shake(0.15)
        if not found then board.banner("It answers", 3, { small = "Your own game begins here" }) end
        found = true
        -- "funke" is the particle kind for sparks
        fx:burst({
            kind = "funke",
            pos = crystal.pos,
            count = 60,
            vel = UP * 1.5,
            spread = 3,
            size = 0.008,
            life = 0.9,
            gravity = 3,
            color = { 0.6, 3.0, 4.0, 1 },
        })
    end,
})

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    -- The crystal floats and gets brighter when someone comes near
    local near = smooth((7 - dist(hero.pos, home)) / 5)
    crystal.pos = home + UP * 0.07 * math.sin(time.now * 1.4)
    crystal.yaw = time.now * 25
    crystal.glow = damp(crystal.glow, 0.6 + 2.4 * near + (store.touched or 0) * 0.4, 3, dt)
    crystal.power = 5 + 9 * crystal.glow
    hero:look(if near > 0.3 then crystal else nil)
end

function draw()
    -- What the keys do, for the first seconds
    board.keys({
        { "move", "Walk" }, { "look", "Look around" }, { "sprint", "Run" }, { "jump", "Jump" }, { "pause", "Menu" },
    }, { secs = 14 })
end
