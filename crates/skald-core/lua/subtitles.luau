-- Untertitel: Sprecher, höchstens zwei Zeilen auf einmal, Zeit nach Lesegeschwindigkeit oder Sprachaufnahme.
-- An/aus, Größe, Hintergrund und Namen gehören dem Spieler (settings: access.subtitles …), der Rest dem Spiel.
local panes = require("skald/panes")
local S = {
    options = {
        width = 1000, -- schmaler liest sich leichter
        pace = 15, -- Zeichen je Sekunde ohne Aufnahme
        rows = 2,
        bottom = 96, -- Abstand vom unteren Rand
    },
}
local now, faint = nil, nil
local lift = 0

-- Was davon in den Einstellungen des Spielers steht
local OWN = { on = "subtitles", size = "subtitle_size", background = "subtitle_background", names = "speaker_names" }

local function percent(k) return k == "size" or k == "background" end
function S.set(o)
    for k, v in o do
        if OWN[k] then
            settings:set("access." .. OWN[k], if percent(k) then v * 100 else v)
        elseif S.options[k] == nil then
            error("subtitles.set: unknown option '" .. k .. "'", 2)
        else
            S.options[k] = v
        end
    end
end
local function size() return settings:get("access.subtitle_size") / 100 end

-- Lesezeit. Chinesisch, Japanisch und Koreanisch sagen mit einem Zeichen mehr
function S.time(text, pace)
    text = ui:plain(text)
    local n = 0
    for _, c in utf8.codes(text) do
        n += if c >= 0x2E80 then 2.4 else 1
    end
    return math.max(1.4, 0.7 + n / (pace or S.options.pace))
end

local function look()
    local s = ui:style("subtitle")
    -- Große Buchstaben brauchen längere Zeilen, sonst wird aus jedem Satz ein Turm
    local room = panes.narrowest()
    local max = math.min(S.options.width * math.max(1, size() / 1.3), room - 80)
    return { style = "subtitle", size = s.size * size(), max = max, even = true, align = 0.5 }
end
-- Zeile zeigen. l: who (Name), text, secs, color, quiet (Nebenbei Gesagtes, weicht der Hauptzeile), view (nur in
-- diesem Bild eines geteilten Bildschirms, sonst in allen), hold (bleibt stehen, bis jemand sie wegnimmt; lange
-- Zeilen blättern trotzdem bis zum letzten Teil)
function S.show(l)
    l.t = 0
    l.secs = l.secs or S.time(l.text)
    -- Lange Zeilen kommen in mehreren Teilen, jeder so lange, wie sein Text braucht
    l.parts = nil
    if l.quiet then faint = l else now = l end
    return l
end
function S.clear(l)
    if not l or now == l then now = nil end
    if not l or faint == l then faint = nil end
end
function S.current() return now end
-- Platz unten frei halten, zum Beispiel für Antworten
function S.lift(v) lift = v end

local function split(l)
    local o = look()
    local rows, max = ui:rows(l.text, o), S.options.rows
    local all = 0
    for _, n in rows do
        all += math.max(n, 1)
    end
    l.parts, l.lang, l.scale, l.max = {}, language.now, size(), o.max
    -- Wartet sie auf eine Taste, wandern ihre Teile in Lesezeit, und der letzte bleibt stehen
    local whole = if l.secs == math.huge then S.time(l.text) else l.secs
    local t = 0
    for i = 1, #rows, max do
        local n = 0
        for k = i, math.min(i + max - 1, #rows) do
            n += math.max(rows[k], 1)
        end
        local secs = whole * n / all
        table.insert(l.parts, { first = i, count = math.min(max, #rows - i + 1), from = t, to = t + secs })
        t += secs
    end
end
local function draw(l)
    local o = look()
    if not l.parts or l.lang ~= language.now or l.scale ~= size() or l.max ~= o.max then split(l) end
    local part = l.parts[#l.parts]
    if not part then return end
    for _, p in l.parts do
        if l.t < p.to then
            part = p
            break
        end
    end
    if not part then return end
    local a = clamp(math.min((l.t - part.from) / 0.15, if l.hold then 1 else (l.secs - l.t) / 0.25), 0, 1)
    if a <= 0 then return end
    if l.quiet then a *= 0.8 end
    panes.each(function(v)
        if l.view and l.view ~= v.n then return end
        -- In einem flachen Bild rückt die Zeile näher an den Rand
        local base = v.y + v.h - (S.options.bottom + lift) * v.h / 1080
        S.paint(v.x + v.w / 2, base, l, o, a, part.first, part.count)
    end)
end

-- Eine Zeile malen, die unten bei `base` endet
function S.paint(x, base, l, o, a, first, count)
    local step = o.size * (ui:style("subtitle").line or 1.65)
    local high = o.size + (count - 1) * step
    local y = base - high
    local w = ui:size(l.text, o)
    -- Ein Hauch Dunkel dahinter, damit man es auch vor Schnee und Feuer lesen kann
    local dim, far = { 0, 0, 0, 0.34 * a }, o.size * 3.4
    ui:rect(x - w / 2 - far * 0.5, y - o.size * 1.9, w + far, high + o.size * 2.6, dim, far * 0.5, far)
    local back = settings:get("access.subtitle_background") / 100
    local named = l.who and l.who ~= "" and settings:get("access.speaker_names")
    if back > 0 then
        local p = o.size * 0.7
        local top = y - p - (if named then o.size * 1.5 else 0)
        ui:rect(x - w / 2 - p * 1.6, top, w + p * 3.2, base + p * 1.1 - top, { 0, 0, 0, back * a }, 4)
    end
    o.alpha, o.first, o.rows = a, first, count
    ui:label(x, y, l.text, o)
    if named then
        local size = ui:style("speaker").size * o.size / ui:style("subtitle").size
        ui:label(x, y - size * 2.1, l.who, { style = "speaker", size = size, color = l.color, align = 0.5, alpha = a })
    end
end
-- Zur Probe, zum Beispiel im Menü. k: Maßstab
function S.sample(x, base, who, text, a, max, k)
    local o = look()
    o.size *= k
    o.max = max
    S.paint(x, base, { who = who, text = text }, o, a, 1, #ui:rows(text, o))
end

on_tick(function(_, real)
    for _, l in { now or false, faint or false } do
        if l then
            l.t += real
            if l.t >= l.secs and not l.hold then S.clear(l) end
        end
    end
end, -80)
on_draw(function()
    if not settings:get("access.subtitles") then return end
    local l = now or faint
    if l then draw(l) end
end, 40)

return S
