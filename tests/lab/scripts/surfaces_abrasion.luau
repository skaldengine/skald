-- Belongs to scenes/surfaces_abrasion.toml. E: rain and sun.
local wet, way = false, 0

function start()
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

function tick(dt)
    way += dt * 0.12
    local x = 0.8 + math.sin(way) * 3.2
    cam.pos = v3(x - 1.6, 1.5, 4.6)
    cam.target = v3(x, 0.6, 0)
    if input:pressed("use") then
        wet = not wet
        world.weather:set(if wet then "rain" else "fair", 3)
    end
end

function draw()
    ui:text(28, 1032, "E  rain", { size = 18, color = { 1, 1, 1, 0.55 }, shadow = 0.8 })
end
