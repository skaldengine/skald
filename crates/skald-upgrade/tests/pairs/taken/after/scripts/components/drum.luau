local Drum = { keys = { near = 2, beat = 1 } }
function Drum:start() self.on = true end
Drum.touched = function(self, who) self:start() end
function Drum.beat(self) end
function Drum:tick(dt)
    local other = { enable = true }
    self.listen = other
end
return old_part(Drum)
