-- Weltenflug, Häuser: Rauch aus den Schornsteinen, die Mühle dreht sich.
local H = {}
-- Der Schornstein sitzt je Bauart woanders. BAUART[i] gehört zu haus_<i - 1>
local KAMIN = { v3(1.9, 6.9, -0.2), v3(-1.3, 6.5, 0.1), v3(-2.8, 8.4, 0.3) }
local BAUART = { 1, 2, 3, 2, 1, 2, 1, 2, 3, 2, 1, 2, 2 }
local fluegel

function H.start()
    for i, art in BAUART do
        local h, o = world:find("haus_" .. i - 1), KAMIN[art]
        local p = h.pos + h.right * o.x + h.forward * -o.z + UP * o.y
        fx:emitter({
            kind = "staub",
            pos = p,
            rate = 5,
            vel = v3(0, 0.9, 0),
            spread = 0.25,
            size = 0.28,
            grow = 2.6,
            life = 6.5,
            drag = 0.25,
            wind = 0.5,
            color = { 0.55, 0.56, 0.60, 0.13 },
        })
    end
    fluegel = world:find("fluegel")
end

-- Mal schneller, mal langsamer
function H.tick()
    if fluegel then fluegel:rotate(38, 0, time.now * 16 + math.sin(time.now * 0.21) * 22) end
end

return H
