-- Belongs to scenes/surfaces_fabric.toml. E: rain and sun, F: from the cloth to the fields and back.
local wet, fields, way = false, false, 0

function start()
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

function tick(dt)
    way += dt * 0.12
    if fields then
        local x = math.sin(way) * 5.5
        cam.pos = v3(x - 1.2, 1.5, 12.6)
        cam.target = v3(x, 0, 9)
    else
        local x = math.sin(way) * 3
        cam.pos = v3(x - 0.9, 1.45, 2.7)
        cam.target = v3(x, 0.55, 0)
    end
    if input:pressed("use") then
        wet = not wet
        world.weather:set(if wet then "rain" else "fair", 3)
    end
    if input:pressed("heavy") then fields = not fields end
end

function draw()
    ui:text(28, 1032, "E  rain    F  cloth and fields", { size = 18, color = { 1, 1, 1, 0.55 }, shadow = 0.8 })
end
