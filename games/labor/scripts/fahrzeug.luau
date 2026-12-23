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
store.lab = { hands = false, passed = 0 }

local function touched()
    return math.abs(input.x) + math.abs(input.y) > 0.2 or input:down("throttle") or input:down("brake")
end

function begin(o)
    local usual = { cars = { player }, rivals = 5, makes = { "kestrel" }, paints = PAINTS, laps = 2, level = 0.85 }
    usual.watch, usual.last = true, false
    race.start(table.clone(o or usual))
    drive.cut()
end
begin()
race.ghost.save("fahrzeug", player)
drive.view = "chase"

local shown = 0
function tick(dt)
    if not store.lab.hands and touched() then
        store.lab.hands = true
        car.driver = nil
    end
    if store.lab.hands then
        drive.input(car, dt)
    else
        shown += dt
    end
    if not store.lab.still then drive.camera(car, dt) end
end
on_draw(function()
    if store.lab.still then return end
    race.hud()
    drive.hud(car)
end)
on("crash", function(e)
    if e.who == player then store.lab.hit = e.speed end
end)
