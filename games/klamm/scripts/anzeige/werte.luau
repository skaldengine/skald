-- Anzeige, Werte im Kampf: Balken des Helden mit Flaschen, Balken des Gegners, Punkt am anvisierten Gegner.
local A = require("anzeige/stand")
local S = require("anzeige/stil")
local HELL, GOLD, MATT = S.HELL, S.GOLD, S.MATT
local f, text, balken = S.farbe, S.text, S.balken
local V = {}

-- Kürbisflaschen
local function flaschen(h, x, y, a)
    local n, m = h.flaschen, h.max_flaschen or 4
    for i = 1, m do
        local cx = x + 9 + (i - 1) * 26
        local da = i <= n
        local c = if da then { 0.84, 0.60, 0.26 } else { 0.22, 0.22, 0.21 }
        ui:rect(cx - 8, y - 4, 16, 16, f(c, a * (if da then 0.95 else 0.6)), 8)
        ui:rect(cx - 5, y - 12, 10, 11, f(c, a * (if da then 0.95 else 0.6)), 5)
        ui:rect(cx - 1.5, y - 17, 3, 6, f(if da then { 0.5, 0.34, 0.16 } else c, a * 0.9), 1)
        if da then ui:rect(cx - 5, y - 1, 3, 6, { 1, 0.9, 0.65, 0.5 * a }, 1.5) end
    end
end

function V.held(h, a)
    if a < 0.01 then return end
    local x, y = 74, 66
    local q = h.f.leben / h.f.max
    balken(x, y, 430, 13, q, h.f.gezeigt / h.f.max, if q < 0.3 then { 0.72, 0.13, 0.09 } else { 0.62, 0.12, 0.09 }, a)
    local aus = math.max(A.aus_ist, 0)
    balken(
        x,
        y + 23,
        300,
        7,
        aus,
        nil,
        if h.atemlos or h.ausdauer <= 0 then { 0.42, 0.36, 0.28 } else { 0.34, 0.52, 0.33 },
        a
    )
    -- Fokus: ab dem Preis der Fähigkeit leuchtet er
    local preis = 0.6
    local bereit = h.fokus / h.max_fokus >= preis
    balken(x, y + 38, 210, 5, A.fok_ist, nil, if bereit then { 0.95, 0.78, 0.42 } else { 0.42, 0.50, 0.55 }, a)
    ui:rect(x + 210 * preis - 1, y + 36, 2, 9, f(GOLD, 0.8 * a))
    if bereit then
        local p = 0.55 + 0.45 * math.sin(A.t * 3.2)
        ui:rect(x - 6, y + 33, 222, 15, { 0.95, 0.75, 0.35, 0.10 * p * a }, 7, 8)
        A.taste(x + 226, y + 50, "use", a * 0.85)
    end
    flaschen(h, x, y + 76, a)
end

-- Haltung: füllt sich von der Mitte, je näher am Bruch, desto heller
local function haltung(b, w, y, a)
    local h = 1 - b.f.haltung / b.f.max_haltung
    if b.f.offen then h = 1 end
    local hb = w * 0.42 * h
    local c = if h > 0.7 then { 1.0, 0.70, 0.26 } else { 0.72, 0.56, 0.32 }
    ui:rect(ui.width / 2 - w * 0.21, y, w * 0.42, 3, { 0, 0, 0, 0.5 * a }, 1.5)
    if h > 0.01 then
        ui:rect(
            ui.width / 2 - hb / 2,
            y - 0.5,
            hb,
            4,
            f(c, a * (if h > 0.7 then 0.8 + 0.2 * math.sin(A.t * 9) else 0.8)),
            2
        )
    end
end

function V.gegner(b, a)
    if a < 0.01 then return end
    local w = math.min(1060, ui.width - 360)
    local x, y = (ui.width - w) / 2, 958
    text(x, y - 20, b.anzeigename, 25, HELL, a, { a = 0, s = 1.2, schatten = 0.6 })
    if A.zahl_t < 2.4 and A.zahl > 0 then
        text(
            x + w,
            y - 20,
            string.format("%d", A.zahl),
            25 + 5 * (A.stoss or 0),
            HELL,
            a * clamp((2.4 - A.zahl_t) / 0.5, 0, 1),
            { a = 1, s = 1 }
        )
    end
    balken(x, y, w, 11, b.f.leben / b.f.max, b.f.gezeigt / b.f.max, { 0.60, 0.10, 0.08 }, a)
    haltung(b, w, y + 20, a)
    if b.stufe >= 3 then
        for i = 1, 2 do
            ui:rect(
                x + w - 8 - (i - 1) * 14,
                y + 20,
                7,
                7,
                f(if i == 1 then { 0.35, 0.95, 0.65 } else MATT, a * (if i == 1 then 0.9 else 0.4)),
                3.5
            )
        end
    end
end

-- Punkt am anvisierten Gegner
function V.marke(b, a)
    local p = b.e:bone("chest")
    if not p then return end
    local x, y, da = ui:project(p)
    if not da then return end
    ui:rect(x - 9, y - 9, 18, 18, { 1, 1, 1, 0.10 * a }, 9, 6)
    ui:rect(x - 3.5, y - 3.5, 7, 7, { 0.98, 0.97, 0.92, 0.92 * a }, 3.5)
end

return V
