-- Belongs to scenes/surfaces.toml: dry, then rain, then the sun returns and everything dries from the top down.
-- E swaps the wall for the same one as a plain texture.
local wall, plain = world:find("wall"), world:find("plain")
local day = {
    { from = 0, name = "fair", takes = 3 },
    { from = 7, name = "rain", takes = 3 },
    { from = 22, name = "fair", takes = 4 },
}
local running, angle = 1, 0

-- true shows the wall as it was before there was contact and layers
function plainly(on)
    plain.visible, wall.visible = on, not on
end

function start()
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

function tick(dt)
    local t = time.now % 40
    for i, d in day do
        if t >= d.from and t < (if day[i + 1] then day[i + 1].from else 40) and running ~= i then
            running = i
            world.weather:set(d.name, d.takes)
        end
    end
    -- The camera walks along the wall and back
    angle += dt * 0.12
    local x = math.sin(angle) * 2.6
    cam.pos = v3(-3.4 + x, 1.65, 7.2 - math.abs(x) * 0.35)
    cam.target = v3(0.5 + x * 0.7, 0.85, 0)
    if input:pressed("use") then plainly(wall.visible) end
end

function draw()
    local text = if wall.visible then "Contact, layers, variation" else "Plain texture"
    ui:text(28, 1032, `E  {text}`, { size = 18, color = { 1, 1, 1, 0.55 }, shadow = 0.8 })
end
