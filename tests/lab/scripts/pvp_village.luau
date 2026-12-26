-- Belongs to scenes/pvp_village.toml: eight against eight for a village, alone with fifteen bots or with others
-- (`skald play --scene pvp_village --host`). Rules in matches/village.toml, cars in rides/kestrel.toml.
-- E = into the car and out again, B = other equipment, V = first or third person, Tab = table
-- N = the other match of this map, only alone: 32 without teams, with loot and a circle that shrinks, rules in
-- matches/village_last.toml. There E also takes a gun from the ground, 4 to 9 use what is in the bag, I opens it.
-- `store.matches = "village_last"` begins with it.
local net = require("skald/net")
local online = require("skald/match/online")
local ride = require("skald/shooter/ride")
require("pvp/signs")

local SETS = { "assault", "breacher", "marksman" }
local game

local function begin(name)
    local solo = name == "village_last"
    game = online.new(name, {
        name = store.name or "You", team = if solo then nil else "amber", loadout = if solo then "bare" else "assault",
        level = store.level or "normal", view = store.view or "first",
    })
end

function start()
    for _, e in world:all("match_ride") do
        ride.new(e, "kestrel")
    end
    begin(store.matches or "village")
end

function tick(dt)
    local me = game.me
    if input:pressed("match") and not net.online then
        return begin(if game.cfg.name == "village" then "village_last" else "village")
    end
    if me and input:pressed("loadout") and me.loadout ~= "bare" then
        game:equip(me, SETS[(table.find(SETS, me.loadout) or 1) % #SETS + 1])
    end
    if me and me.alive and input:pressed("ping") then game:point(me) end
    online.update(dt)
end

function draw() game:draw() end
