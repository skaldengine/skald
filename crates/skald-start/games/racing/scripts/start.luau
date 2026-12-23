-- Belongs to scenes/start.toml: one race against four others. The kart stands in cars/kart.toml, the road in
-- tracks/loop.toml. More: skald docs cars, skald docs racing
local drive = require("skald/drive")
local race = require("skald/race")
local board = require("skald/board")
local glyphs = require("skald/glyphs")
local score = require("skald/score")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local LAPS, RIVALS, LEVEL = 3, 4, 0.72 -- level: 1 uses all the grip there is
local NAMES = { "Ada", "Bruno", "Cleo", "Dario" }
local COLORS = { "paint_blue", "paint_yellow", "paint_green", "paint_violet" }

local player = world:find("player")
local over, since, record = false, 0, false
local lost = 0 -- seconds without getting on
player.car.help = 0.7 -- 0: only what the kart has itself, 1: it forgives everything

local function again() world:load("start") end

function start()
    local paints = {}
    for _, c in COLORS do
        table.insert(paints, { paint = c, helmet = c })
    end
    race.start({
        cars = { player },
        laps = LAPS,
        rivals = RIVALS,
        names = NAMES,
        level = LEVEL,
        paints = paints,
        on_finish = function()
            over, since = true, 0
            local place = race.place(player)
            if player.car.best then record = score.best("lap", player.car.best, "low") end
            audio:play(if place <= 3 then "win" else "lose")
            -- The kart rolls on by itself while the results are shown
            player.car.driver = { level = 0.4, pace = 9 }
            emit("finished", { place = place })
        end,
    })
    audio:loop("wind", "wind", 0.2, 2)
    local best = score.record("lap") -- stays saved
    local small = `{LAPS} laps, {RIVALS} rivals`
    if best then small ..= `. Your best lap: {score.time(best)}` end
    board.banner("TITLE", 2.4, { small = small })
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
    drive.camera(player.car, dt)
    if over then
        since += dt
        if since > 1.5 and input:pressed("use") then again() end
        return
    end
    drive.input(player.car, dt)
    -- Off the road, the wrong way round or not moving: after a moment the screen shows the way out
    local car = player.car
    local bad = car.off_track or car.wrong_way or math.abs(car.speed) < 1
    lost = if race.state == "racing" and bad then lost + dt else 0
    -- Out in the fields there is nothing to see
    if race.state == "racing" and not car.across then car:reset() end
end

-- What the keys do, for the device that is in use
local function controls()
    local x, y = 64, 1020
    x += glyphs.action("left", x, y, 34) + 6
    for _, h in {
        { "right", "Steer" }, { "throttle", "Throttle" }, { "brake", "Brake" }, { "handbrake", "Handbrake" },
        { "camera", "Camera" }, { "reset", "Back on the road" },
    } do
        x += glyphs.hint(h[1], h[2], x, y, 34) + 34
    end
end
local function results()
    local rows = {}
    for _, r in race.order() do
        local name = if r.car == player then "You" else r.car.name
        local time = if r.time then score.time(r.time) else "on the way"
        table.insert(rows, { `{r.place}  {name}`, time, mark = r.car == player })
    end
    board.list(rows, { title = `Place {race.place(player)}` })
    local x, y = ui.width / 2, 540 + #rows * 20 + 90
    local best = player.car.best
    if best then
        local text = (if record then "New best lap: " else "Best lap: ") .. score.time(best)
        ui:text(x, y, text, { size = 26, align = 0.5, shadow = 0.7 })
    end
    if since > 1.5 then glyphs.hint("use", "Race again", x - 75, y + 50, 38) end
end

function draw()
    race.hud({ names = { player = "You" } })
    drive.hud(player.car)
    if over then return results() end
    if race.state ~= "racing" or race.clock < 6 then
        controls()
    elseif lost > 2.5 then
        glyphs.hint("reset", "Back on the road", ui.width / 2 - 100, 400, 40)
    end
end
