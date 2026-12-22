-- Wirkung, Schläge: Ringe, Warnkreise, Blitze und der Einschlag einer schweren Waffe.
local W = require("wirkung/stand")
local JADE = { 1.2, 6.5, 3.8, 1 }

function W.ring(p, von, bis, dauer, farbe, breite)
    fx:ring { pos = p, from = von, to = bis, life = dauer, width = breite or 0.8, color = farbe or JADE }
end

-- Radius des Rings zu einem Zeitpunkt, gleiche Kurve wie im Programm
function W.ring_radius(von, bis, q) return von + (bis - von) * (1 - (1 - clamp(q, 0, 1)) ^ 1.7) end

function W.warnkreis(p, r, dauer, farbe)
    fx:ring { pos = p, from = r, to = r, life = dauer, width = r, color = farbe or { 0.9, 4.2, 2.6, 0.55 } }
end

function W.blitz(p, stark)
    stark = stark or 1
    local oben = p + v3(rand(-3, 3), 26, rand(-3, 3))
    fx:bolt { from = oben, to = p, color = { 8, 16, 13, 1 }, width = 0.11 * stark, life = 0.34, jag = 1.0 }
    fx:bolt {
        from = oben + v3(1, -4, 0.5),
        to = p + v3(rand(-0.4, 0.4), 0, rand(-0.4, 0.4)),
        color = { 3, 9, 7, 1 },
        width = 0.05,
        life = 0.22,
        jag = 1.3,
    }
    W.licht(p + UP * 1.4, { 0.55, 1, 0.88 }, 190 * stark, 0.28, 24)
    W.zeichen("riss", p, rand(0, 360), 1.35 * stark, 3.2, { glut = 2.2 })
    W.funken(p + UP * 0.1, UP, 34, { 4, 9, 7, 1 })
    W.steine(p, 14, 6)
    W.staub(p, 10, 0.3, 2.4)
    W.klang("blitz", p, { range = 90 })
    W.beben(0.55 * stark, p)
end

-- Kurze Blitze über eine Strecke, für Klinge und Klaue
function W.knistern(a, b, k)
    fx:bolt { from = a, to = b, color = { 1.0, 3.0, 2.4, 1 }, width = 0.02 * (k or 1), life = 0.12, jag = 0.35 }
end

-- Einschlag einer schweren Waffe
function W.einschlag(p, stark, feuer)
    W.zeichen("riss", p, rand(0, 360), 1.5 * stark, 5, { glut = if feuer then 2.6 else 0.0 })
    W.steine(p, math.floor(26 * stark), 5.5 + stark)
    W.staub(p, math.floor(22 * stark), 0.34, 3.2)
    W.funken(p + UP * 0.1, UP, math.floor(26 * stark), if feuer then { 2, 8, 5, 1 } else nil)
    if feuer then
        W.flamme(p, math.floor(16 * stark), 0.5, v3(0.6, 0.05, 0.6), 2.6)
        W.glut(p, 18, 3)
        W.licht(p + UP * 0.8, { 0.3, 1, 0.65 }, 150 * stark, 0.5, 18)
    end
    fx:burst {
        kind = "gischt",
        pos = p + UP * 0.1,
        count = math.floor(16 * stark),
        area = v3(0.8, 0, 0.8),
        vel = UP * 3.2,
        spread = 2.6,
        size = 0.10,
        grow = 1.8,
        life = 0.7,
        gravity = 11,
        color = { 0.7, 0.78, 0.8, 0.30 },
    }
    W.beben(0.85 * stark, p)
end

return W
