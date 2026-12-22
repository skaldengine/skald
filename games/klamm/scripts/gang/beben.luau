-- Der Gang: etwas Großes atmet im Berg. Klang, Beben, Staub und Steinchen von der Decke, die Kristalle schlagen
-- schneller.
-- beben{ staerke = 0.4, klang = "drache_knurren", hoch = 0.6 }   in go() benutzen
local G = require("gang/stand")

return function(o)
    local e = G.weg.e
    local laut = o.laut or 0.9
    audio:play(o.klang, { pos = e.pos + dir_of(e.yaw) * 30 + UP * 6, vol = laut, pitch = o.hoch or 0.6, range = 220 })
    wait(0.35)
    G.puls, G.takt = G.T.puls.beben[1], G.T.puls.beben[2]
    cam:shake(o.staerke)
    if o.staerke > 0.25 then
        audio:play("stein_faellt", { pos = e.pos + dir_of(e.yaw) * 5 + UP * 2, vol = 0.6 * laut, range = 30 })
    end
    for _ = 1, math.ceil(4 + 24 * o.staerke) do
        local q = e.pos + dir_of(e.yaw + rand(-35, 35)) * rand(1.5, 9) + UP * 3.2
        fx:burst {
            kind = "staub",
            pos = q,
            count = 3,
            area = v3(0.9, 0.3, 0.9),
            vel = UP * -1.2,
            spread = 0.4,
            size = 0.2,
            grow = 4,
            life = 2.4,
            drag = 0.6,
            gravity = 0.4,
            color = { 0.20, 0.19, 0.17, 0.035 },
        }
        fx:burst {
            kind = "brocken",
            pos = q,
            count = 4,
            area = v3(0.5, 0.1, 0.5),
            spread = 0.5,
            size = 0.02,
            life = 1.6,
            gravity = 9.8,
            color = { 0.2, 0.21, 0.21, 1 },
        }
        wait(rand(0.03, 0.12))
    end
    wait(2.5)
    G.puls, G.takt = G.T.puls.ruhe[1], G.T.puls.ruhe[2]
end
