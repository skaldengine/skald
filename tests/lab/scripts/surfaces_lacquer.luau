-- Belongs to scenes/surfaces_lacquer.toml. E: rain and sun, F: day and night.
local wet, night, way = false, false, 0

function start()
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

function tick(dt)
    way += dt * 0.1
    local x = 1.5 + math.sin(way) * 8
    cam.pos = v3(x - 2.5, 1.55, 7.2)
    cam.target = v3(x, 0.55, 0.4)
    if input:pressed("use") then
        wet = not wet
        world.weather:set(if wet then "rain" else "fair", 3)
    end
    if input:pressed("heavy") then
        night = not night
        world.sky.time = if night then 22.6 else 9.6
    end
end

function draw()
    ui:text(28, 1032, "E  rain    F  night", { size = 18, color = { 1, 1, 1, 0.55 }, shadow = 0.8 })
end
