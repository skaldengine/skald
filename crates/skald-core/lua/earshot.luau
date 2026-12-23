-- Geräusche zum Sehen: Zeichen rund um die Mitte zeigen, woher etwas kommt und was es ist, für alle, die es nicht
-- hören (Einstellung access.sounds). Gezeigt wird nur, was dieser Rechner jetzt spielt. Beschreibung in
-- docs/en/sound.md#sounds-to-see
local E = {
    -- Halbmesser als Anteil der Bildhöhe, Sekunden, so viele je Bild, leiser als `faint` zeigt sich nichts
    radius = 0.27, secs = 1.4, most = 12, faint = 0.03,
    ink = { 0.95, 0.96, 0.98 }, back = { 0.02, 0.025, 0.03 },
    -- Name eines Klangs → "step", "shot", "blast", "other", "" = nie. Ohne Eintrag entscheidet, was im Namen steht
    names = {},
    kinds = {
        { "step", { "step", "foot", "boot", "shoe" } },
        { "blast", { "blast", "boom", "explo", "grenade", "thunder" } },
        { "shot", { "shot", "gun", "rifle", "pistol" } },
    },
    -- Wer hier zusieht: ein Ding oder eine Funktion (Nummer des Bilds) → Ding. Seine Geräusche zeigt niemand
    own = nil,
    -- (Geräusch, Nummer des Bilds) → 0 bis 1, so deutlich
    weigh = nil,
}
local marks = {}

function E.kind(name)
    if E.names[name] then return E.names[name] end
    local low = string.lower(name)
    for _, x in E.kinds do
        for _, word in x[2] do
            if string.find(low, word, 1, true) then return x[1] end
        end
    end
    return "other"
end
local function mine(h, n)
    local e = if type(E.own) == "function" then E.own(n) else E.own
    if e and e.alive then return h.on ~= nil and h.on.id == e.id or vector.magnitude(h.pos - e.pos) < 2.2 end
    return vector.magnitude(h.pos - cam:view(n).pos) < 1.2
end
-- Dasselbe noch einmal vom selben Fleck frischt das Zeichen auf, sonst kommt eins dazu
local function note(h, n, kind, k)
    local count, oldest, m = 0, nil, nil
    for i, o in marks do
        if o.n ~= n then continue end
        count += 1
        oldest = oldest or i
        if o.kind == kind and vector.magnitude(o.pos - h.pos) < 3 then m = o end
    end
    if not m then
        if count >= E.most then table.remove(marks, oldest) end
        m = { n = n, kind = kind }
        table.insert(marks, m)
    end
    m.pos, m.t, m.k = h.pos, time.now, k
end
local function listen(n)
    for _, h in audio:heard(cam:view(n).pos) do
        if h.loud < E.faint then continue end
        local kind = E.kind(h.name)
        if kind == "" or mine(h, n) then continue end
        local k = if E.weigh then E.weigh(h, n) else 1
        if k > 0 then note(h, n, kind, k * clamp(0.4 + math.sqrt(h.loud) * 0.8, 0, 1)) end
    end
end

local function dot(x, y, r, c) ui:ring(x, y, r, r, 1, c) end
-- Ein Zeichen. out: { x, y } nach außen, s: Größe, c: Farbe. Darf ersetzt oder ergänzt werden
E.draw = {
    step = function(x, y, out, s, c)
        local ax, ay = -out[2] * s * 0.42, out[1] * s * 0.42
        dot(x + ax + out[1] * s * 0.3, y + ay + out[2] * s * 0.3, s * 0.3, c)
        dot(x - ax - out[1] * s * 0.3, y - ay - out[2] * s * 0.3, s * 0.3, c)
    end,
    shot = function(x, y, out, s, c)
        for j = -1, 1 do
            local a = j * 0.6
            local dx = out[1] * math.cos(a) - out[2] * math.sin(a)
            local dy = out[1] * math.sin(a) + out[2] * math.cos(a)
            local r = if j == 0 then 1 else 0.7
            ui:line(x - out[1] * s * 0.5, y - out[2] * s * 0.5, x + dx * s * r, y + dy * s * r, s * 0.2, c)
        end
    end,
    blast = function(x, y, _, s, c)
        dot(x, y, s * 0.4, c)
        ui:ring(x, y, s * 0.95, s * 0.2, 1, c)
    end,
    other = function(x, y, _, s, c) ui:ring(x, y, s * 0.5, s * 0.2, 1, c) end,
}
local function ink(c, a) return { c[1], c[2], c[3], a } end
local function show(n)
    local x, y, w, h = 0, 0, ui.width, 1080
    if cam.views > 1 then x, y, w, h = ui:view(n) end
    local eye = cam:view(n)
    local from, see = eye.pos, yaw_to(eye.pos, eye.target)
    local cx, cy, r = x + w / 2, y + h / 2, h * E.radius
    for i = #marks, 1, -1 do
        local m = marks[i]
        if m.n ~= n then continue end
        local t = (time.now - m.t) / E.secs
        if t >= 1 or t < 0 then
            table.remove(marks, i)
            continue
        end
        local a = math.rad(wrap(yaw_to(from, m.pos) - see))
        local out = { -math.sin(a), -math.cos(a) }
        local px, py, s = cx + out[1] * r, cy + out[2] * r, math.max(h / 1080, 0.6) * (10 + 7 * m.k)
        local fade = m.k * math.min(1, (1 - t) * 1.6)
        dot(px, py, s * 1.45, ink(E.back, 0.55 * fade))
        local f = E.draw[m.kind] or E.draw.other
        f(px, py, out, s, ink(E.ink, fade))
        -- Deutlich über oder unter einem: ein Winkel daneben
        local up = m.pos.y - from.y
        if math.abs(up) > 2.2 and math.abs(up) > dist(m.pos, from) * 0.35 then
            local v, bx = if up > 0 then -1 else 1, px + s * 2.1
            ui:line(bx - s * 0.45, py - v * s * 0.25, bx, py + v * s * 0.25, s * 0.2, ink(E.ink, fade))
            ui:line(bx, py + v * s * 0.25, bx + s * 0.45, py - v * s * 0.25, s * 0.2, ink(E.ink, fade))
        end
    end
end
on_draw(function()
    if not settings:get("access.sounds") then
        if #marks > 0 then marks = {} end
        return
    end
    for n = 1, cam.views do
        listen(n)
        show(n)
    end
end, 35)
-- Für Prüfungen: was gerade zu sehen ist, { n, kind, pos, k, t }
function E.marks() return marks end

return E
