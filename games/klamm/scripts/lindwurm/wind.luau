-- Lindwurm, Wind der Flügel: Staub und Laub unter dem Abschlag, Fahnen feuchter Luft an den Spitzen.
local flug = require("drachenflug")
local NAMEN = require("lindwurm/knochen").NAMEN
local norm, floor = vector.normalize, math.floor
local M = {}

-- Druck unter dem Flügel, wenn der Boden nah ist. h = Ort der Hand
function M.druck(d, h)
    local y = world:ground(h.x, h.z)
    local wa = world:water(h.x, h.z)
    local nass = wa and wa.y > y
    if nass then y = wa.y end
    local nah = clamp(1 - (h.y - y) / 13, 0, 1) * d.druck
    if d.boden and h.y - d.boden < 9 then
        y = d.boden
        nah = clamp(1 - (h.y - y) / 11, 0, 1) * d.druck
        nass = false
    end
    if nah > 0.05 then
        local m = v3(h.x, y + 0.2, h.z)
        local farbe = if nass then { 0.85, 0.92, 0.96, 0.16 } else { 0.42, 0.37, 0.30, 0.13 }
        for _ = 1, 5 do
            local r = norm(v3(rand(-1, 1), 0.02, rand(-1, 1)))
            fx:burst {
                kind = "staub",
                pos = m + r * 1.6,
                count = 2,
                vel = r * rand(6, 12) * (0.5 + nah),
                spread = 1.2,
                size = 0.5,
                grow = 6,
                life = 1.7,
                drag = 2.2,
                wind = 0.5,
                color = farbe,
            }
        end
        if nass then
            world:ripple(m, 2.4, 2.2 * nah)
        else
            fx:burst {
                kind = "brocken",
                pos = m,
                count = floor(8 * nah),
                area = v3(3, 0, 3),
                vel = UP * 3,
                spread = 5,
                size = rand(0.012, 0.03),
                life = 2.2,
                gravity = 3.5,
                drag = 1.1,
                wind = 1.2,
                color = { 0.16, 0.13, 0.05, 1 },
            }
        end
    end
end

-- Fahnen an den Spitzen, wenn er schnell zieht
function M.fahnen(d, dt)
    if not d.still and flug.wirkung > 0 and d.v > 34 and d.nah and d.nah < 140 and rand() < dt * 40 * flug.wirkung then
        local p = d.e:bone(NAMEN[if rand() < 0.5 then 1 else 2].f[1][3])
        fx:burst {
            kind = "staub",
            pos = p,
            count = 1,
            vel = d.pv[8] * 0.12,
            spread = 0.2,
            size = 0.10,
            grow = 5,
            life = 0.9,
            drag = 1,
            color = { 0.93, 0.96, 1, 0.09 },
        }
    end
end

return M
