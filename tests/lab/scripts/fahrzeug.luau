-- Cars: a race against five others over two laps. Untouched, the lab drives itself and shows the car from outside.
local drive = require("skald/drive")
local race = require("skald/race")
local player = world:find("player")
local car = player.car
local PAINTS = {
    { fahrzeug_paint = "fahrzeug_paint_red", fahrzeug_number = "fahrzeug_number_22" },
    {
        fahrzeug_paint = "fahrzeug_paint_green",
        fahrzeug_caliper = "fahrzeug_lamp_red",
        fahrzeug_number = "fahrzeug_number_31",
    },
    {
        fahrzeug_paint = "fahrzeug_paint_orange",
        fahrzeug_second = "fahrzeug_second_black",
        fahrzeug_number = "fahrzeug_number_46",
    },
    {
        fahrzeug_paint = "fahrzeug_paint_silver",
        fahrzeug_second = "fahrzeug_second_black",
        fahrzeug_number = "fahrzeug_number_58",
    },
    { fahrzeug_paint = "fahrzeug_paint_black", fahrzeug_number = "fahrzeug_number_93" },
}
-- `store.still = true` from outside, for pictures: the camera of the lab and what it writes on the screen stay away
store.still = nil
local hands = false -- somebody drives

local function touched()
    return math.abs(input.x) + math.abs(input.y) > 0.2 or input:down("throttle") or input:down("brake")
end

function begin(o)
    local usual = { cars = { player }, rivals = 5, makes = { "kestrel" }, paints = PAINTS, laps = 2, level = 0.85 }
    usual.watch, usual.last, usual.replay = true, false, true
    race.start(table.clone(o or usual))
    drive.cut()
end
-- 2 to 4 people at one screen, each with a device of their own: `skald eval "share(2)"`. The rest of the six are
-- rivals. Whoever does not touch anything is driven
local seats = {}
local DEVICES = { "keys", "pad1", "pad2", "pad3" }
function share(n)
    local all = {}
    cam:split(n, { gap = 4 })
    for i = 1, n do
        local e = if i == 1 then player else world:spawn({ name = "seat " .. i, car = "kestrel", paint = PAINTS[i] })
        seats[i] = drive.seat(e, { input = input:device(DEVICES[i]), view = if i == 2 then "cockpit" else "chase" })
        seats[i]:place(i, cam:view(i))
        all[i] = e
    end
    begin({
        players = all, rivals = 6 - n, makes = { "kestrel" }, paints = PAINTS, laps = 2, level = 0.85, watch = true,
    })
end
begin()
race.ghost.save("fahrzeug", player)
drive.view = "chase"

-- What happened so far once more: `skald eval "replay()"`, with { moments = true } only crashes and overtaking
function replay(o)
    race.replay.play(o)
end

local shown = 0
function tick(dt)
    for _, s in seats do
        local i = s.device
        if s.e.car.driver and math.abs(i.x) + i:value("throttle") + i:value("brake") > 0.2 then s.e.car.driver = nil end
        s:drive(dt)
        s:look(dt)
    end
    if #seats > 0 then return end
    if not hands and touched() then
        hands = true
        car.driver = nil
    end
    if hands then
        drive.input(car, dt)
    else
        shown += dt
    end
    if not store.still then drive.camera(car, dt) end
end
on_draw(function()
    if store.still then return end
    for _, s in seats do
        race.hud({ player = s.e, pane = s.pane })
        s:hud()
    end
    if #seats > 0 then return end
    race.hud()
    drive.hud(car)
end)
