-- Der Ort, gemeinsamer Stand: wie jadegrün alles ist, die Grundwerte aller Lichter und wie sie danach leuchten.
-- jade_k = 0…1, puls_k und takt = Herzschlag der Kristalle, brocken = was gerade fällt,
-- grund[tag] = { { e, power, fire, glow, an } … } wie in der Szene
local M = { jade_k = 0, puls_k = 0, takt = 0.55, grund = {}, brocken = {} }
local JADE = v3(0.25, 1.0, 0.62)
local WEISS = v3(1, 1, 1)
M.FEUER = { "feuerschale", "thronfeuer" }

-- Alle Feuer und Lampen nach jade_k und g.an leuchten lassen
function M.stelle()
    local farbe = lerp(WEISS, JADE, M.jade_k)
    for _, tag in M.FEUER do
        for _, g in M.grund[tag] or {} do
            g.e.fire = g.fire * g.an * (1 + 0.35 * M.jade_k)
            g.e.fire_tint = farbe
            g.e.glow = g.glow * g.an * (1 - 0.85 * M.jade_k)
            -- Glut, Funken und Rauch aus dem Effekt "brazier" der Szene
            fx:rate(g.e, g.an)
            fx:color(g.e, { lerp(1, 0.1, M.jade_k), lerp(1, 1.35, M.jade_k), lerp(1, 3.6, M.jade_k), 1 })
        end
    end
    for _, tag in { "lampenlicht", "lampen" } do
        for _, g in M.grund[tag] or {} do
            local k = 1 - 0.8 * M.jade_k
            g.e.power, g.e.glow = g.power * k, g.glow * k
        end
    end
end

return M
