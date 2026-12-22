-- Anzeige, Stil: Farben, Schrift und Balken, wie sie überall im Bild gleich aussehen.
local S = { HELL = { 0.93, 0.92, 0.88 }, GOLD = { 0.86, 0.72, 0.46 }, MATT = { 0.62, 0.63, 0.62 } }

-- Farbe c mit Deckkraft a
function S.farbe(c, a) return { c[1], c[2], c[3], a } end

-- o = { a = Ausrichtung 0…1, s = Abstand der Buchstaben, schatten }
function S.text(x, y, s, gr, c, a, o)
    o = o or {}
    ui:text(
        x,
        y,
        s,
        { size = gr, color = S.farbe(c, a), align = o.a or 0.5, spacing = o.s or 0, shadow = o.schatten or 0.5 }
    )
end

-- Balken: dunkle Rinne, nachlaufender Rest, Füllung mit feinem Licht oben
function S.balken(x, y, b, h, q, rest, farbe, a)
    ui:rect(x - 2, y - 2, b + 4, h + 4, { 0, 0, 0, 0.55 * a }, 2)
    ui:rect(x, y, b, h, { 0.08, 0.085, 0.08, 0.7 * a }, 1)
    if rest and rest > q then ui:rect(x + b * q, y, b * (rest - q), h, { 0.80, 0.68, 0.42, 0.85 * a }, 1) end
    if q > 0.001 then
        ui:gradient(
            x,
            y,
            b * q,
            h,
            { farbe[1] * 1.15, farbe[2] * 1.15, farbe[3] * 1.15, a },
            { farbe[1] * 0.62, farbe[2] * 0.62, farbe[3] * 0.62, a },
            true
        )
        if q < 0.999 then ui:rect(x + b * q - 1.5, y - 1, 2, h + 2, { 1, 0.96, 0.86, 0.75 * a }) end
    end
end

return S
