-- Glows brightly while `on` is set, and weakly while it is not
local Glows = component({
    on = false, -- glows brightly
    low = slider(0.05, 0, 5), -- how bright it is while off
    high = slider(2.4, 0, 5), -- how bright it is while on
    speed = slider(6, 1, 20), -- how fast it changes
})

function Glows:start() self.object.glow = self.low end

function Glows:tick(dt)
    self.object.glow = damp(self.object.glow, if self.on then self.high else self.low, self.speed, dt)
end

return Glows
