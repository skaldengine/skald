-- Floats and turns, and shines once `lit` is set
local Crystal = component({
    lit = false, -- a lamp shines on it
    power = slider(9, 0, 50), -- of its light, once it is lit
})

function Crystal:start()
    self.home, self.time, self.bright = self.object.local_pos, rand(0, 10), 0
    self.light = self.object:get("light")
end

function Crystal:tick(dt)
    self.time += dt
    self.bright = damp(self.bright, if self.lit then 1 else 0, 5, dt)
    self.object.glow = 0.08 + 2.4 * self.bright
    self.object.local_pos = self.home + UP * (0.12 * self.bright + 0.03 * math.sin(self.time * 1.6))
    self.object.local_yaw += (12 + 40 * self.bright) * dt
    if self.light then self.light.power = self.power * self.bright end
end

return Crystal
