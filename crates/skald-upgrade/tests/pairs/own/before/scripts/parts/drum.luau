-- Beats when somebody comes near
local parts = require("skald/parts")
local Drum = {}
Drum.keys = { near = 2, sound = parts.need("string"), once = parts.may("boolean") }
function Drum:tick(dt)
    if self.e.pos.y > 1 then return end
end
return Drum
