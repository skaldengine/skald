-- Anzeige im Kampf. Schmal, still, nur da, wenn sie gebraucht wird.
--   anzeige.update(dt, held); anzeige.draw(held, boss); anzeige.hinweis("attack", "Angriff"); anzeige.titel(…), anzeige.gefallen(), anzeige.sieg()
local A = { boss_an = 0, held_an = 0, zahl = 0, zahl_t = 9, sperre = nil, melde = nil, pause = false, wahl = 1, titel_an = false, t = 0 }
local HELL, GOLD, MATT = { 0.93, 0.92, 0.88 }, { 0.86, 0.72, 0.46 }, { 0.62, 0.63, 0.62 }
local function f(c, a) return { c[1], c[2], c[3], a } end
local function text(x, y, s, gr, c, a, o) o = o or {}; ui:text(x, y, s, { size = gr, color = f(c, a), align = o.a or 0.5, spacing = o.s or 0, shadow = o.schatten or 0.5 }) end
-- Tasten je nach Gerät. Buchstabe oder Wort im Kästchen
local TASTE = {
    attack = { "Maus L", "X" }, heavy = { "Maus R", "Y" }, dodge = { "Leer", "B" }, jump = { "Strg", "A" }, block = { "F", "LB" }, heal = { "R", "Kreuz oben" }, lock = { "Q", "R3" }, use = { "E", "LB + Y" }, sprint = { "Umschalt", "LT" }, skip = { "Leer", "A" }, pause = { "Esc", "Start" }, enter = { "Enter", "A" },
}
A.TASTE = TASTE
function A.taste(x, y, k, a)
    local t = TASTE[k]; local s = if input.pad then t[2] else t[1]
    local w = math.max(ui:measure(s, 17, 0.5) + 20, 30)
    ui:rect(x, y - 21, w, 30, { 0.02, 0.025, 0.025, 0.72 * a }, 5); ui:rect(x, y + 7, w, 2, f(GOLD, 0.65 * a), 1)
    text(x + w / 2, y, s, 17, HELL, a, { s = 0.5 })
    return w
end
-- Balken: dunkle Rinne, nachlaufender Rest, Füllung mit feinem Licht oben
local function balken(x, y, b, h, q, rest, farbe, a, o)
    o = o or {}
    ui:rect(x - 2, y - 2, b + 4, h + 4, { 0, 0, 0, 0.55 * a }, 2)
    ui:rect(x, y, b, h, { 0.08, 0.085, 0.08, 0.7 * a }, 1)
    if rest and rest > q then ui:rect(x + b * q, y, b * (rest - q), h, { 0.80, 0.68, 0.42, 0.85 * a }, 1) end
    if q > 0.001 then
        ui:gradient(x, y, b * q, h, { farbe[1] * 1.15, farbe[2] * 1.15, farbe[3] * 1.15, a }, { farbe[1] * 0.62, farbe[2] * 0.62, farbe[3] * 0.62, a }, true)
        if q < 0.999 then ui:rect(x + b * q - 1.5, y - 1, 2, h + 2, { 1, 0.96, 0.86, 0.75 * a }) end
    end
end
-- Schaden am Boss sammelt sich, solange die Treffer schnell genug folgen
function A.schaden(n) if A.zahl_t > 1.9 then A.zahl = 0 end; A.zahl += n; A.zahl_t = 0; A.stoss = 1 end
function A.meldung(oben, unten, dauer, farbe) A.melde = { oben = oben, unten = unten, t = 0, d = dauer or 4, farbe = farbe or HELL } end
function A.hinweis(k, s, dauer) A.tipp = { k = k, s = s, t = 0, d = dauer or 4 } end
function A.update(dt, h, im_kampf)
    local r = time.real_dt
    A.t += r; A.zahl_t += dt; A.stoss = math.max(0, (A.stoss or 0) - r * 5)
    if A.melde then A.melde.t += r; if A.melde.t > A.melde.d then A.melde = nil end end
    if A.tipp then A.tipp.t += r; if A.tipp.t > A.tipp.d then A.tipp = nil end end
    -- Werte des Helden zeigen sich im Kampf oder wenn etwas fehlt
    local voll = h.f.leben >= h.f.max and h.ausdauer >= h.max_ausdauer - 1
    A.held_an = damp(A.held_an, if A.sperre then 0 elseif im_kampf or not voll then 1 else 0, 5, r)
    A.boss_an = damp(A.boss_an, if A.boss_zeigen and not A.sperre then 1 else 0, 3.5, r)
    -- Ziffern und Balken laufen weich
    A.aus_ist = damp(A.aus_ist or 1, h.ausdauer / h.max_ausdauer, 18, r); A.fok_ist = damp(A.fok_ist or 0, h.fokus / h.max_fokus, 9, r)
end
local function held(h, a)
    if a < 0.01 then return end
    local x, y = 74, 66
    local q = h.f.leben / h.f.max
    balken(x, y, 430, 13, q, h.f.gezeigt / h.f.max, if q < 0.3 then { 0.72, 0.13, 0.09 } else { 0.62, 0.12, 0.09 }, a)
    local aus = math.max(A.aus_ist, 0)
    balken(x, y + 23, 300, 7, aus, nil, if h.atemlos or h.ausdauer <= 0 then { 0.42, 0.36, 0.28 } else { 0.34, 0.52, 0.33 }, a)
    -- Fokus: ab dem Preis der Fähigkeit leuchtet er
    local preis = 0.6; local bereit = h.fokus / h.max_fokus >= preis
    balken(x, y + 38, 210, 5, A.fok_ist, nil, if bereit then { 0.95, 0.78, 0.42 } else { 0.42, 0.50, 0.55 }, a)
    ui:rect(x + 210 * preis - 1, y + 36, 2, 9, f(GOLD, 0.8 * a))
    if bereit then
        local p = 0.55 + 0.45 * math.sin(A.t * 3.2); ui:rect(x - 6, y + 33, 222, 15, { 0.95, 0.75, 0.35, 0.10 * p * a }, 7, 8)
        A.taste(x + 226, y + 50, "use", a * 0.85)
    end
    -- Kürbisflaschen
    local n, m = h.flaschen, h.max_flaschen or 4
    for i = 1, m do
        local cx = x + 9 + (i - 1) * 26; local cy = y + 76; local da = i <= n
        local c = if da then { 0.84, 0.60, 0.26 } else { 0.22, 0.22, 0.21 }
        ui:rect(cx - 8, cy - 4, 16, 16, f(c, a * (if da then 0.95 else 0.6)), 8); ui:rect(cx - 5, cy - 12, 10, 11, f(c, a * (if da then 0.95 else 0.6)), 5); ui:rect(cx - 1.5, cy - 17, 3, 6, f(if da then { 0.5, 0.34, 0.16 } else c, a * 0.9), 1)
        if da then ui:rect(cx - 5, cy - 1, 3, 6, { 1, 0.9, 0.65, 0.5 * a }, 1.5) end
    end
end
local function gegner(b, a)
    if a < 0.01 then return end
    local w = math.min(1060, ui.width - 360); local x, y = (ui.width - w) / 2, 958
    text(x, y - 20, b.anzeigename, 25, HELL, a, { a = 0, s = 1.2, schatten = 0.6 })
    if A.zahl_t < 2.4 and A.zahl > 0 then text(x + w, y - 20, string.format("%d", A.zahl), 25 + 5 * (A.stoss or 0), HELL, a * clamp((2.4 - A.zahl_t) / 0.5, 0, 1), { a = 1, s = 1 }) end
    balken(x, y, w, 11, b.f.leben / b.f.max, b.f.gezeigt / b.f.max, { 0.60, 0.10, 0.08 }, a)
    -- Haltung: füllt sich von der Mitte, je näher am Bruch, desto heller
    local h = 1 - b.f.haltung / b.f.max_haltung
    if b.f.offen then h = 1 end
    local hb = w * 0.42 * h; local c = if h > 0.7 then { 1.0, 0.70, 0.26 } else { 0.72, 0.56, 0.32 }
    ui:rect(ui.width / 2 - w * 0.21, y + 20, w * 0.42, 3, { 0, 0, 0, 0.5 * a }, 1.5)
    if h > 0.01 then ui:rect(ui.width / 2 - hb / 2, y + 19.5, hb, 4, f(c, a * (if h > 0.7 then 0.8 + 0.2 * math.sin(A.t * 9) else 0.8)), 2) end
    if b.stufe >= 3 then for i = 1, 2 do ui:rect(x + w - 8 - (i - 1) * 14, y + 20, 7, 7, f(if i == 1 then { 0.35, 0.95, 0.65 } else MATT, a * (if i == 1 then 0.9 else 0.4)), 3.5) end end
end
-- Punkt am anvisierten Gegner
local function marke(b, a)
    local p = b.e:bone("chest"); if not p then return end
    local x, y, da = ui:project(p)
    if not da then return end
    ui:rect(x - 9, y - 9, 18, 18, { 1, 1, 1, 0.10 * a }, 9, 6); ui:rect(x - 3.5, y - 3.5, 7, 7, { 0.98, 0.97, 0.92, 0.92 * a }, 3.5)
end
function A.draw(h, b, anvisiert)
    held(h, A.held_an)
    if b then gegner(b, A.boss_an); if anvisiert and not A.sperre then marke(b, 1); if b.f.offen and dist(h.e.pos, b.e.pos) < 5.5 and h.zustand ~= "vollstrecken" then local x, y, da = ui:project(b.e:bone("chest") + UP * 0.9); if da then A.taste(x - 26, y, "attack", 0.6 + 0.4 * math.sin(A.t * 7) ^ 2) end end end end
    if A.tipp and not A.sperre then
        local q = A.tipp; local a = clamp(math.min(q.t / 0.4, (q.d - q.t) / 0.5), 0, 1)
        local wt = ui:measure(q.s, 22, 0.6); local x = ui.width / 2 - (wt + 60) / 2; ui:rect(x - 60, 818, wt + 220, 52, { 0, 0, 0, 0.42 * a }, 26, 30); local wk = A.taste(x, 850, q.k, a); text(x + wk + 14, 850, q.s, 22, HELL, a, { a = 0, s = 0.6 })
    end
    local m = A.melde
    if m then
        local a = clamp(math.min(m.t / 0.9, (m.d - m.t) / 1.1), 0, 1); local breit = ui.width; local gr = 74 + 5 * smooth(m.t / m.d)
        ui:gradient(0, 420, breit, 80, { 0, 0, 0, 0 }, { 0, 0, 0, 0.62 * a }, true); ui:rect(0, 500, breit, 64, { 0, 0, 0, 0.62 * a }); ui:gradient(0, 564, breit, 80, { 0, 0, 0, 0.62 * a }, { 0, 0, 0, 0 }, true)
        text(breit / 2, 556, m.oben, gr, m.farbe, a, { s = 9 + 5 * m.t / m.d, schatten = 0 })
        if m.unten then text(breit / 2, 606, m.unten, 28, HELL, 0.85 * a * clamp((m.t - 0.8) / 0.8, 0, 1), { s = 3 }) end
    end
end
-- Name des Bosses beim Auftritt: groß, links unten, mit feiner Linie
function A.name(oben, unten, dauer) A.namen = { o = oben, u = unten, t = 0, d = dauer or 4.2 } end
function A.draw_name()
    local n = A.namen; if not n then return end
    n.t += time.real_dt; if n.t > n.d then A.namen = nil; return end
    local a = clamp(math.min(n.t / 0.8, (n.d - n.t) / 0.9), 0, 1); local x, y = 150, 800; local k = smooth(clamp(n.t / 1.4, 0, 1))
    ui:gradient(0, 640, ui.width, 440, { 0, 0, 0, 0 }, { 0, 0, 0, 0.45 * a }, true)
    text(x, y, n.o, 82, HELL, a, { a = 0, s = 6 + 3 * k, schatten = 1 }); ui:rect(x + 3, y + 22, 520 * k, 2, f(GOLD, 0.8 * a)); text(x + 4, y + 58, n.u, 27, GOLD, a * clamp((n.t - 0.5) / 0.8, 0, 1), { a = 0, s = 4 })
end
-- ---------------------------------------------------------------- Titel und Pause
local STEUERUNG = { { "attack", "Schlag" }, { "heavy", "Schwerer Schlag, halten lädt" }, { "dodge", "Ausweichen, zweimal rollt" }, { "block", "Blocken, im letzten Moment parieren" }, { "jump", "Springen" }, { "heal", "Trinken" }, { "use", "Geisterschlag, wenn der Fokus reicht" }, { "lock", "Gegner erfassen" }, { "sprint", "Rennen" } }
local function wahl(liste, x, y, a, al)
    if input:pressed("down") then A.wahl = A.wahl % #liste + 1; audio:play("ui_auswahl", { vol = 0.6 }) elseif input:pressed("up") then A.wahl = (A.wahl - 2) % #liste + 1; audio:play("ui_auswahl", { vol = 0.6 }) end
    for i, s in liste do
        local an = i == A.wahl; local w = ui:measure(s, 28, 2)
        if an then ui:gradient(x - (if al == 0 then 40 else w / 2 + 60), y + (i - 1) * 58 - 34, w + 120, 46, { 0.86, 0.72, 0.46, 0.20 * a }, { 0.86, 0.72, 0.46, 0 }, false) end
        text(x, y + (i - 1) * 58, s, 28, if an then HELL else MATT, a, { a = al or 0.5, s = 2 })
    end
    if input:pressed("use") or input:pressed("jump") or input:pressed("attack") then input:consume("use"); input:consume("jump"); input:consume("attack"); audio:play("ui_auswahl", { vol = 0.8 }); return A.wahl end
    return nil
end
function A.draw_titel(name, unter, liste, a)
    ui:gradient(0, 0, ui.width * 0.66, 1080, { 0, 0, 0, 0.86 * a }, { 0, 0, 0, 0 }, false)
    text(150, 430, name, 128, HELL, a, { a = 0, s = 14, schatten = 0.2 }); ui:rect(154, 462, 560, 2, f(GOLD, 0.75 * a)); text(155, 508, unter, 26, { 0.98, 0.86, 0.62 }, a, { a = 0, s = 3.5, schatten = 1 })
    return if a > 0.9 then wahl(liste, 155, 660, a, 0) else nil
end
function A.draw_pause(liste)
    ui:rect(0, 0, ui.width, 1080, { 0.005, 0.01, 0.01, 0.80 })
    text(ui.width * 0.27, 300, "Pause", 66, HELL, 1, { a = 0.5, s = 8 }); ui:rect(ui.width * 0.27 - 120, 330, 240, 2, f(GOLD, 0.7))
    for i, s in STEUERUNG do local y = 318 + (i - 1) * 56; local x = ui.width * 0.52; A.taste(x, y, s[1], 0.95); text(x + 150, y, s[2], 21, MATT, 1, { a = 0, s = 0.6 }) end
    return wahl(liste, ui.width * 0.27, 470, 1, 0.5)
end
return A
