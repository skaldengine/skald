-- Cars on a landscape: two rivals and the player race along a road the land has laid. Untouched, the car drives itself.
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
}
store.lab = { hands = false }

local function touched()
    return math.abs(input.x) + math.abs(input.y) > 0.2 or input:down("throttle") or input:down("brake")
end
local usual = { cars = { player }, rivals = 2, makes = { "kestrel" }, paints = PAINTS, laps = 1, level = 0.8 }
usual.watch = true
race.start(usual)
drive.view = "chase"

function tick(dt)
    if not store.lab.hands and touched() then
        store.lab.hands = true
        car.driver = nil
    end
    if store.lab.hands then drive.input(car, dt) end
    if not store.lab.still then drive.camera(car, dt) end
end
on_draw(function()
    if store.lab.still then return end
    race.hud()
    drive.hud(car)
end)
