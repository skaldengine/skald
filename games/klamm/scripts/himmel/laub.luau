-- Himmel, Laub und Pollen: treiben im Wind um die Kamera.
local M = require("himmel/stand")
local norm, cross = vector.normalize, vector.cross

return function(dt)
    local L = M.laub * M.dichte
    if L <= 0 then return end
    local k = cam.pos
    local r = norm(flat(cam.target - k) + v3(0, 0, 1e-3))
    local w = norm(v3(0.5, 0, 0.35)) * (0.4 + world.env.wind)
    if rand() < dt * 9 * L then
        local p = k + r * rand(4, 26) + cross(r, UP) * rand(-14, 14) + UP * rand(-1, 7)
        fx:burst {
            kind = "glut",
            pos = p,
            count = 1,
            area = v3(3, 2, 3),
            vel = w * 0.5,
            spread = 0.35,
            size = rand(0.004, 0.008),
            life = rand(4, 8),
            drag = 0.3,
            wind = 0.5,
            color = { 0.5, 0.42, 0.24, 0.5 },
        }
    end
    if rand() < dt * 1.5 * L then
        local p = k + r * rand(6, 24) + cross(r, UP) * rand(-14, 14) + UP * rand(5, 12) - w * 3
        fx:burst {
            kind = "brocken",
            pos = p,
            count = 1,
            vel = w * rand(0.8, 1.8) - UP * 0.5,
            spread = 0.5,
            size = rand(0.018, 0.032),
            life = 9,
            gravity = 0.55,
            drag = 0.8,
            wind = 1.1,
            color = if rand() < 0.5 then { 0.32, 0.18, 0.05, 1 } else { 0.16, 0.20, 0.06, 1 },
        }
    end
end
