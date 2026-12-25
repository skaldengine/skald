-- Cars: a racing game around the driving. Untouched, the car drives itself and the camera changes to the cockpit.
local drive = require("skald/drive")
local race = require("skald/race")
local shop = require("skald/race/workshop")
local series = require("skald/race/series")
local livery = require("skald/race/livery")
local drift = require("skald/race/drift")
local menu = require("skald/menu")
local player = world:find("player")
local car = player.car
-- `store.still = true` from outside, for pictures: the camera of the lab and what it writes on the screen stay away
store.still = nil
local hands = false -- somebody drives

local function touched()
    return math.abs(input.x) + math.abs(input.y) > 0.2 or input:down("throttle") or input:down("brake")
end

-- The save of the lab stays out of it: this workshop is new every time
shop.start({ money = 9000, file = "workshops/fahrzeug", name = "fahrzeug_werkstatt" })
shop.reset()
shop.fit("kestrel", "chip")
shop.fit("kestrel", "sport_springs")
shop.tune("kestrel", "rear_bar", 1.2)
shop.apply(car)
livery.apply(player, "fahrzeug_silber")
drive.aids.default("normal", { frail = 0.5 })
drive.aids.apply(car)
drive.mirror = true

local function begin()
    -- This scene is the first round already. From a menu it is series.begin("fahrzeug_cup"), which changes to it
    series.enter("fahrzeug_cup", true)
    series.race({
        player = player, watch = not hands, grid = 0.6, countdown = 1.5,
        on_finish = function(_, result)
            print(`place {result.place}, {result.money} earned, {shop.money()} in the bank`)
        end,
    })
    drive.cut()
end
begin()
race.ghost.save("fahrzeug_werkstatt", player)
drift.watch(player)
drive.view = "chase"

local function pause()
    local back
    local more = {
        { "Workshop", function() shop.menu(car, { back = back }) end },
        { "Paint", function() livery.menu(player, { back = back }) end },
        { "Driving aids", function() drive.aids.menu({ car = car, back = back }) end },
    }
    function back() menu.pause({ title = shop.money() .. " credits", restart = begin, more = more }) end
    back()
end

function tick(dt)
    if input:pressed("pause") then pause() end
    if not hands and touched() then
        hands = true
        car.driver = nil
    end
    if hands then
        drive.input(car, dt)
    elseif not store.still then
        drive.view = if time.now % 24 > 14 then "cockpit" else "chase"
    end
    if not store.still then drive.camera(car, dt) end
end
on_draw(function()
    if store.still then return end
    drive.dash(car)
    race.hud({ names = { player = "You" }, delta = "fahrzeug_werkstatt" })
    drift.hud(player)
    if drive.view ~= "cockpit" then drive.hud(car) end
end)
