-- Belongs to scenes/glass_rain.toml: the headlamp sways a little, the door moves in the wind.
local lamp, door = world:find("headlamp"), world:find("door")
local yaw, open = lamp.yaw, door.yaw

function tick(dt)
    lamp.yaw = yaw + 1.2 * math.sin(time.now * 0.7)
    door.yaw = open + 4 * math.sin(time.now * 0.5) + 2 * math.sin(time.now * 1.3)
end
