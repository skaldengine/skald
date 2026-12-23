-- parts.NAME_glow: a light that comes on when somebody is near. How a part is built: skald docs building-blocks
local who = require("skald/who")
local Glow = { keys = { reach = 5, power = 40, dark = 0 } } -- every key and its default

function Glow.new() return { near = 0 } end
function Glow:tick(dt) -- self.e = the thing, self.o = its options
    local _, far = who.near(self.e.pos)
    self.near = damp(self.near, if far < self.o.reach then 1 else 0, 4, dt)
    self.e.power = lerp(self.o.dark, self.o.power, self.near)
    self.e.glow = 0.02 + 1.6 * self.near
end
return Glow
