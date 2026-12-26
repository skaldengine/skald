-- Comes on when somebody is near. How a component is built: skald docs objects
local who = require("skald/who")

local Glow = component({
    reach = slider(5, 0, 30, "m"), -- from how far away it notices somebody
    power = slider(40, 0, 200), -- how strong its light gets
    dark = 0, -- how strong it is while nobody is there
})

function Glow:start()
    self.light = self.object:get("light") or error("NAME_glow needs a light on the same object", 0)
    self.near = 0
end

function Glow:tick(dt)
    local _, far = who.near(self.object.pos)
    self.near = damp(self.near, if far < self.reach then 1 else 0, 4, dt)
    self.light.power = lerp(self.dark, self.power, self.near)
    self.object.glow = 0.02 + 1.6 * self.near
end

return Glow
