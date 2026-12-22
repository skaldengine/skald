-- Der Ort, Leben in der Luft: Staub im Lichtschacht, Funken über den Schalen.
local M = require("hoehle_licht/stand")

local SCHACHT, stau = v3(0.424, 0.866, -0.265), 0

-- Staub tanzt im Licht, das schräg durch die Öffnung fällt
local function staub(dt)
    stau += dt * 46
    while stau > 1 do
        stau -= 1
        local w, r = rand(0, 2 * math.pi), 6.4 * math.sqrt(rand())
        local p = v3(math.cos(w) * r, 0, math.sin(w) * r) + SCHACHT * rand(0.4, 11)
        fx:burst({
            kind = "staub",
            pos = p,
            count = 1,
            area = { 0.5, 0.5, 0.5 },
            vel = v3(0.05, -0.05, 0.03),
            spread = 0.09,
            size = rand(0.008, 0.02),
            life = rand(5, 9),
            gravity = 0,
            drag = 0.1,
            wind = 0.25,
            color = { 1.3, 1.2, 1.0, 0.75 },
        })
    end
end

-- Funken über brennenden Schalen
local function funken(dt)
    for _, tag in M.FEUER do
        for _, g in M.grund[tag] or {} do
            if g.an and g.an > 0.5 and rand() < dt * 2.2 then
                fx:burst({
                    kind = "glut",
                    pos = g.e.pos + UP * (g.hoch or 1.5),
                    count = 1,
                    area = { 0.3, 0.1, 0.3 },
                    vel = UP * 1.6,
                    spread = 0.5,
                    size = rand(0.008, 0.016),
                    life = rand(1.4, 3),
                    gravity = -0.35,
                    drag = 0.5,
                    wind = 0.5,
                    color = if M.jade_k > 0.5 then { 0.5, 5, 2.6, 1 } else { 6, 2.2, 0.5, 1 },
                })
            end
        end
    end
end

return function(dt)
    if cam.pos.z < 34 then
        staub(dt)
        funken(dt)
    end
end
