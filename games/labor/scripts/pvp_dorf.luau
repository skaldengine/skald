-- Belongs to scenes/pvp_dorf.toml: eight against eight for a village, alone with fifteen bots or with others
-- (`skald play --scene pvp_dorf --host`). Rules in matches/dorf.toml, cars in rides/kestrel.toml.
-- E = into the car and out again, B = other equipment, V = first or third person, Tab = table
local online = require("skald/match/online")
local ride = require("skald/shooter/ride")
require("pvp/signs")

local SETS = { "assault", "breacher", "marksman" }
local game

function start()
    for _, e in world:all("match_ride") do
        ride.new(e, "kestrel")
    end
    game = online.new("dorf", {
        name = store.name or "You", team = "amber", loadout = "assault", level = store.level or "normal",
        view = store.view or "first",
    })
end

function tick(dt)
    local me = game.me
    if me and input:pressed("loadout") then
        game:equip(me, SETS[(table.find(SETS, me.loadout) or 1) % #SETS + 1])
    end
    if me and me.alive and input:pressed("ping") then game:point(me) end
    online.update(dt)
end

function draw() game:draw() end
