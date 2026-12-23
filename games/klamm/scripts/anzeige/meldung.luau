-- Anzeige, Meldungen: Hinweis mit Taste, große Meldung in der Mitte, Name beim Auftritt.
local A = require("anzeige/stand")
local S = require("anzeige/stil")
local HELL, GOLD = S.HELL, S.GOLD
local f, text = S.farbe, S.text
local V = {}

function A.meldung(oben, unten, dauer, farbe)
    A.melde = { oben = oben, unten = unten, t = 0, d = dauer or 4, farbe = farbe or HELL }
end

function A.hinweis(k, s, dauer) A.tipp = { k = k, s = s, t = 0, d = dauer or 4 } end

-- Name des Bosses beim Auftritt: groß, links unten, mit feiner Linie
function A.name(oben, unten, dauer) A.namen = { o = oben, u = unten, t = 0, d = dauer or 4.2 } end

function A.draw_name()
    local n = A.namen
    if not n then return end
    n.t += time.real_dt
    if n.t > n.d then
        A.namen = nil
        return
    end
    local a = clamp(math.min(n.t / 0.8, (n.d - n.t) / 0.9), 0, 1)
    local x, y = 150, 800
    local k = smooth(clamp(n.t / 1.4, 0, 1))
    ui:gradient(0, 640, ui.width, 440, { 0, 0, 0, 0 }, { 0, 0, 0, 0.45 * a }, true)
    text(x, y, n.o, 82, HELL, a, { a = 0, s = 6 + 3 * k, schatten = 1 })
    ui:rect(x + 3, y + 22, 520 * k, 2, f(GOLD, 0.8 * a))
    text(x + 4, y + 58, n.u, 27, GOLD, a * clamp((n.t - 0.5) / 0.8, 0, 1), { a = 0, s = 4 })
end

-- Hinweis unten in der Mitte
local function tipp(q)
    local a = clamp(math.min(q.t / 0.4, (q.d - q.t) / 0.5), 0, 1)
    local wt = ui:measure(q.s, 22, 0.6)
    local x = ui.width / 2 - (wt + 60) / 2
    ui:rect(x - 60, 818, wt + 220, 52, { 0, 0, 0, 0.42 * a }, 26, 30)
    local wk = if q.k then A.taste(x, 850, q.k, a) else 0
    text(x + wk + 14, 850, q.s, 22, HELL, a, { a = 0, s = 0.6 })
end

-- Große Meldung quer durchs Bild
local function melde(m)
    local a = clamp(math.min(m.t / 0.9, (m.d - m.t) / 1.1), 0, 1)
    local breit = ui.width
    local gr = 74 + 5 * smooth(m.t / m.d)
    ui:gradient(0, 420, breit, 80, { 0, 0, 0, 0 }, { 0, 0, 0, 0.62 * a }, true)
    ui:rect(0, 500, breit, 64, { 0, 0, 0, 0.62 * a })
    ui:gradient(0, 564, breit, 80, { 0, 0, 0, 0.62 * a }, { 0, 0, 0, 0 }, true)
    text(breit / 2, 556, m.oben, gr, m.farbe, a, { s = 9 + 5 * m.t / m.d, schatten = 0 })
    if m.unten then text(breit / 2, 606, m.unten, 28, HELL, 0.85 * a * clamp((m.t - 0.8) / 0.8, 0, 1), { s = 3 }) end
end

function V.draw()
    if A.tipp and not A.sperre then tipp(A.tipp) end
    if A.melde then melde(A.melde) end
end

return V
