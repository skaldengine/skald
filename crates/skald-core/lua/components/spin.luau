local Spin = component({
    speed = slider(90, -720, 720, "°/s"),
    float = slider(0.1, 0, 2, "m"),
    every = slider(3, 0.1, 20, "s"),
})
Spin.main = "speed"
Spin.help = {
    "Turns and floats",
    speed = "How fast it turns",
    float = "How far it floats up and down",
    every = "How long it takes to float up and down once",
}

function Spin:start()
    self.home, self.yaw, self.time = self.object.local_pos, self.object.local_yaw, rand(0, 10)
end
function Spin:tick(dt)
    self.time += dt
    self.object.local_yaw = self.yaw + self.time * self.speed
    if self.float > 0 then
        self.object.local_pos = self.home + UP * self.float * math.sin(self.time / self.every * 2 * math.pi)
    end
end

return Spin
