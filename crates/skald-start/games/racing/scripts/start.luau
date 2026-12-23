-- Belongs to scenes/start.toml: one race against four others. The kart stands in cars/kart.toml, the road in
-- tracks/loop.toml. More: skald docs cars, skald docs racing
local drive = require("skald/drive")
local race = require("skald/race")
local board = require("skald/board")
local score = require("skald/score")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local LAPS, RIVALS, LEVEL = 3, 4, 0.72 -- level: 1 uses all the grip there is
local COLORS = { "paint_blue", "paint_yellow", "paint_green", "paint_violet" }

local player = world:find("player")
local over, since, record = nil, 0, false
player.car.help = 0.7 -- 0: only what the kart has itself, 1: it forgives everything

function start()
    local paints = {}
    for _, c in COLORS do
        table.insert(paints, { paint = c, helmet = c })
    end
    race.start({
        cars = { player },
        laps = LAPS,
        rivals = RIVALS,
        level = LEVEL,
        paints = paints,
        on_finish = function(results)
            over, since = results, 0
            local place = race.place(player)
            record = score.best("lap", player.car.best or 999, "low")
            audio:play(if place <= 3 then "win" else "lose")
            emit("finished", { place = place })
        end,
    })
    audio:loop("wind", "wind", 0.2, 2)
    board.banner("TITLE", 2.4, { small = `{LAPS} laps, {RIVALS} rivals` })
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ note = CREDIT }) end
    if over then
        since += dt
        -- The kart rolls on by itself while the results are shown
        player.car.driver = player.car.driver or { level = 0.4, pace = 9 }
        if since > 1.5 and input:pressed("use") then world:load("start") end
    else
        drive.input(player.car, dt)
    end
    drive.camera(player.car, dt)
end

function draw()
    race.hud()
    drive.hud(player.car)
    if not over then return end
    local rows = {}
    for _, r in over do
        local name = if r.car == player then "You" else r.car.name
        table.insert(rows, { `{r.place}  {name}`, score.time(r.best or 0), mark = r.car == player })
    end
    board.list(rows, { title = if record then "New best lap" else `Place {race.place(player)}` })
    board.note("Press use to race again", 0.3)
end
