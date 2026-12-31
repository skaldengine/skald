-- Belongs to scenes/glass_trail.toml: the car drives past again and again, the strip of glass stays behind it.
-- `store.speed` in m/s, `store.follow = true` takes the camera along.
local car, tail = world:find("car"), world:find("tail")
local FROM, TO, BACK = 44, -44, v3(0, 0.97, 2.2)
store.speed = 25
store.follow = false
local z = FROM

function tick(dt)
    z -= store.speed * dt
    if z < TO then
        z = FROM
        car:teleport(v3(0, 0, z), 0)
        tail:teleport(v3(0, 0, z) + BACK, 0)
    end
    car.pos = v3(0, 0, z)
    tail.pos = car.pos + BACK
    if store.follow then
        cam.pos = v3(2.2, 1.8, z + 9)
        cam.target = v3(0, 0.2, z + 3)
    end
end
