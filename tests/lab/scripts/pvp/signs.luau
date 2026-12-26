-- What the matches of the lab leave behind and sound like: bullet holes, blood, and what only the own player hears.
-- For scenes pvp, pvp_loot and pvp_village.
local match = require("skald/match")

-- What is left of a bullet in a wall. Any other surface takes `any`
local impact = require("skald/shooter/impact")
impact.holes.any = { decal = "pvp_hole_stone", size = 0.070 }
impact.holes.metal = { decal = "pvp_hole_metal", size = 0.034 }
impact.holes.wood = { decal = "pvp_hole_wood", size = 0.055 }
impact.holes.glass = { decal = "pvp_hole_glass", size = 0.22, cells = 4 }
-- And of a hit: on the clothes, and on what is behind
impact.wound = { decal = "pvp_blood", size = 0.13, cells = 4, depth = 0.3, life = 14 }
impact.splash = { decal = "pvp_blood", size = 0.55, cells = 4, depth = 0.5, life = 60 }

local function me() return match.now and match.now.me end

-- The own hits: head, armour and the last one sound different
local sounds = require("skald/match/board").look.sounds
sounds.hit, sounds.down = "ui_pvp_hits", "ui_pvp_corpse"
-- How places and flags change hands
on("match:flag", function(n)
    if not me() then return end
    audio:play(if (n.team == me().team) == (n.what == "returned") then "ui_pvp_zone" else "ui_pvp_lost")
end)
on("match:zone", function(n)
    if n.what ~= "taken" or not me() then return end
    audio:play(if n.team == me().team then "ui_pvp_zone" else "ui_pvp_lost")
end)

return true
