-- Belongs to scenes/modelle.toml. E: door and gate open and close, F: from one place to the next.
local parts = require("skald/parts")
-- Where the camera stands and looks, and how far it walks to both sides
local places = {
    { name = "yard", pos = v3(-1.0, 1.9, -9.5), target = v3(0.5, 1.3, 4), walk = 5 },
    { name = "masonry", pos = v3(29.0, 1.9, -11), target = v3(30.0, 2.4, 6), walk = 8 },
    { name = "factory", pos = v3(-27.5, 1.9, -8), target = v3(-27.5, 1.5, 5), walk = 5 },
    { name = "the rest", pos = v3(-0.5, 1.8, -37), target = v3(-0.5, 1.2, -28), walk = 7 },
}
local at, way = 1, 0

function start()
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

function tick(dt)
    way += dt * 0.12
    local p = places[at]
    local side = v3(math.sin(way) * p.walk, 0, 0)
    cam.pos = p.pos + side
    cam.target = p.target + side * 0.8
    if input:pressed("use") then
        for _, name in { "door/vorrat_door_leaf", "gate/vorrat_gate_leaf" } do
            local door = parts.of(world:find(name), "door")
            if door then door:toggle() end
        end
    end
    if input:pressed("heavy") then at = at % #places + 1 end
end

function draw()
    local text = `E  door and gate    F  next place ({places[at].name})`
    ui:text(28, 1032, text, { size = 18, color = { 1, 1, 1, 0.55 }, shadow = 0.8 })
end
