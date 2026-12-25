local Driver = component({
    speed = 22,
    lamps = objects("lamp_l", "lamp_r"),
})
Driver.help = { "Drives a car with the keys", speed = "Top speed in m/s", lamps = "Lamps it switches" }

function Driver:start()
    self.car = self.object:get("vehicle")
    cam:use(self.object:find("driver_cam"))
end

function Driver:tick(dt)
    self.car.drive = if self.car.speed < self.speed then input.y else 0
    self.car.steer = input.x
    if input:pressed("use") then
        for _, lamp in self.lamps do
            lamp.active = not lamp.active
        end
    end
end

return Driver
