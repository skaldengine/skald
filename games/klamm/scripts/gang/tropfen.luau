-- Der Gang, Tropfen: fallen vor der Kamera von der Decke und zerspringen, feiner Dunst treibt im Licht der Lampen.
local G = require("gang/stand")
local bald, dunst = 0, 0

local function faellt(p, y, h)
    local t = math.sqrt(2 * h / 9.8)
    fx:burst {
        kind = "staub",
        pos = v3(p.x, y + h, p.z),
        count = 1,
        size = 0.009,
        life = t,
        gravity = 9.8,
        color = { 1.6, 1.7, 1.8, 0.9 },
    }
    go(function()
        wait(t)
        fx:burst {
            kind = "staub",
            pos = v3(p.x, y + 0.03, p.z),
            count = 6,
            vel = UP * 0.9,
            spread = 0.7,
            size = 0.006,
            life = 0.28,
            gravity = 9.8,
            color = { 1.4, 1.5, 1.6, 0.8 },
        }
    end)
end

return function(dt)
    if G.s < 1 or G.s > 122 then return end
    local c = cam.pos
    local f = vector.normalize(flat(cam.target - c) + v3(0, 0, -1e-4))
    local r = v3(-f.z, 0, f.x)
    bald -= dt
    if bald < 0 then
        bald = rand(0.12, 0.6)
        local p = c + f * rand(2, 9) + r * rand(-1.4, 1.4)
        local y = world:ground(p.x, p.z)
        if math.abs(y - c.y) < 4 then faellt(p, y, math.max(c.y + 1.3 - y, 0.2)) end
    end
    -- Schwebstaub, nur wo der Weg läuft
    dunst += dt * 9
    while dunst > 1 do
        dunst -= 1
        fx:burst {
            kind = "staub",
            pos = c + f * rand(1.2, 7) + r * rand(-1.2, 1.2) + UP * rand(-1.0, 0.8),
            count = 1,
            vel = v3(0.02, 0.02, -0.03),
            spread = 0.05,
            size = rand(0.003, 0.007),
            life = rand(3, 6),
            gravity = 0,
            drag = 0.1,
            wind = 0.1,
            color = { 1.0, 1.0, 0.95, 0.5 },
        }
    end
end
