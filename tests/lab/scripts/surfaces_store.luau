-- Belongs to scenes/surfaces_store.toml. E: rain and sun, F: from the samples to the long walls and back.
local wet, walls, way = false, false, 0

function start()
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

function tick(dt)
    way += dt * 0.12
    if walls then
        local x = math.sin(way) * 7
        cam.pos = v3(x - 2, 1.7, 5.2)
        cam.target = v3(x, 1.3, 11)
    else
        local x = math.sin(way) * 4.6
        cam.pos = v3(x - 0.8, 1.7, 5.0)
        cam.target = v3(x, 1.2, 0)
    end
    if input:pressed("use") then
        wet = not wet
        world.weather:set(if wet then "rain" else "fair", 3)
    end
    if input:pressed("heavy") then walls = not walls end
end

function draw()
    ui:text(28, 1032, "E  rain    F  samples and long walls", { size = 18, color = { 1, 1, 1, 0.55 }, shadow = 0.8 })
end
