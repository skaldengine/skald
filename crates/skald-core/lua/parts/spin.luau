-- Dreht sich und schwebt
local Spin = { keys = { speed = 90, float = 0.1, every = 3 } }
function Spin.new(e) return { t = rand(0, 10) } end
function Spin:tick(dt)
    self.t += dt
    local o = self.o
    self.e.yaw = self.yaw + self.t * o.speed
    if o.float > 0 then self.e.pos = self.home + UP * o.float * math.sin(self.t / o.every * 2 * math.pi) end
end
return Spin
