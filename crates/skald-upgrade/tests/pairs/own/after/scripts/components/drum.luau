-- Beats when somebody comes near
local Drum = {}
Drum.keys = { near = 2, sound = need("text"), once = may("yes_no") }
function Drum:tick(dt)
    if self.e.pos.y > 1 then return end
end
return old_part(Drum)
