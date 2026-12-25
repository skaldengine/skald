-- scene: fahrzeug_werkstatt
-- time: 220
-- Bot for `skald test`: parts change the physics and cost money, the rivals fit the class, rain comes and the line the
-- cars drive on dries before the rest of the road, and the cup pays at the end.
local race = require("skald/race")
local shop = require("skald/race/workshop")
local drift = require("skald/race/drift")
local player = world:find("player")
local car = player.car
local checked, wettest, gap, paid = false, 0, 0, nil

on("series", function(e) paid = e end)

local function check()
    if not car.built then fail("the workshop did not change the car") end
    local want = car:spec("rear.bar", true) * 1.2 * 1.2
    if math.abs(car:spec("rear.bar") - want) > 0.5 then fail(`the rear bar is {car:spec("rear.bar")}, not {want}`) end
    local base = shop.rate("kestrel")
    local more = shop.rate("kestrel", "race_engine")
    if more.kw <= base.kw or more.points <= base.points then fail(`a race engine rates {more.points}`) end
    local money = shop.money()
    if money ~= 9000 - 900 - 1200 then fail(`{money} are left in the bank`) end
    if shop.buy("kestrel", "race_engine") then
        if shop.money() ~= money - 5200 then fail("the engine was not paid") end
    else
        fail("there was enough money for the engine")
    end
    if shop.buy("kestrel", "carbon") then fail("bought panels without money") end
    for _, name in { "Ada", "Bruno", "Cleo" } do
        local e = world:find(name)
        if not e then fail(`{name} does not race`) end
        if not e.car.built then fail(`{name} got no parts`) end
        if e.car:rating().points > shop.limit("X") then fail(`{name} is too fast for the class`) end
    end
    if not drift.see(player) then fail("nobody counts the drift") end
end
return function()
    if race.state ~= "racing" and race.state ~= "finished" then return {} end
    if not checked then
        checked = true
        check()
    end
    local line, beside = world:track_wet()
    wettest = math.max(wettest, beside)
    gap = math.max(gap, beside - line)
    if race.state == "finished" then
        if wettest < 0.2 then fail(`the rain never wetted the road: {wettest}`) end
        if not paid or paid.place < 1 or not paid.over then fail("the cup did not end") end
        local dry = string.format("%.2f", gap)
        pass(`place {paid.place}, road wet to {string.format("%.2f", wettest)}, line drier by {dry}`)
    end
    if time.now > 210 then fail(`nobody finished, the player is at {car.along} m`) end
    return {}
end
