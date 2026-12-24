-- Belongs to scenes/pvp_beute.toml: eight people, one machete each, and what lies on the floor. Alone with bots, or
-- `skald play --scene pvp_beute --host`. E = take or change a gun, 4 and 5 = bandage and plate, I = open the bag
local online = require("skald/match/online")
require("pvp/signs")

local game

function start()
    game = online.new("depot_letzte", {
        name = store.name or "You", loadout = "bare", level = store.level or "normal", view = store.view or "first",
        fair = true,
    })
end
function tick(dt)
    local me = game.me
    if me and me.alive and input:pressed("ping") then game:point(me) end
    online.update(dt)
end
function draw() game:draw() end
