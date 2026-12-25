-- Belongs to scenes/himmel_dach.toml: carries the roof to and fro with 6 m/s, lamp and camera go with it.
local roof, lamp = world:find("roof"), world:find("lamp")
local SPEED, HALF = 6, 5
local EYE = v3(0, 1.7, 1.8)

function tick()
    local way = (time.now * SPEED) % (4 * HALF)
    local x = if way < 2 * HALF then way - HALF else 3 * HALF - way
    roof.pos = v3(x, 3.1, 0)
    lamp.pos = v3(x, 1.95, -0.6)
    cam.pos = v3(x, 0, 0) + EYE
    cam.target = v3(x, 0.4, -2.6)
end
