-- Untertitel: Sprecher, höchstens zwei Zeilen auf einmal, Zeit nach Lesegeschwindigkeit oder Sprachaufnahme.
-- Was der Spieler einstellt, steht in S.options und bleibt im Spielstand.
local S = {
    options = {
        on = true,
        size = 1, -- 0.7 bis 1.6
        background = 0, -- 0 bis 1
        names = true,
        width = 1000, -- schmaler liest sich leichter
        pace = 15, -- Zeichen je Sekunde ohne Aufnahme
        rows = 2,
        bottom = 96, -- Abstand vom unteren Rand
    },
}
local now, faint = nil, nil
local lift = 0

function S.set(o)
    for k, v in o do
        if S.options[k] == nil then error("subtitles.set: unknown option '" .. k .. "'", 2) end
        S.options[k] = v
    end
    store._subtitles = S.options
end
for k, v in store._subtitles or {} do
    if S.options[k] ~= nil then S.options[k] = v end
end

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
    return { style = "subtitle", size = s.size * S.options.size, max = S.options.width, even = true, align = 0.5 }
end
-- Zeile zeigen. l: who (Name), text, secs, color, quiet (Nebenbei Gesagtes, weicht der Hauptzeile)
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
    l.parts, l.lang, l.scale = {}, language.now, S.options.size
    local t = 0
    for i = 1, #rows, max do
        local n = 0
        for k = i, math.min(i + max - 1, #rows) do
            n += math.max(rows[k], 1)
        end
        local secs = l.secs * n / all
        table.insert(l.parts, { first = i, count = math.min(max, #rows - i + 1), from = t, to = t + secs })
        t += secs
    end
end
local function draw(l, base)
    if not l.parts or l.lang ~= language.now or l.scale ~= S.options.size then split(l) end
    local part = l.parts[#l.parts]
    for _, p in l.parts do
        if l.t < p.to then
            part = p
            break
        end
    end
    local a = clamp(math.min((l.t - part.from) / 0.15, (l.secs - l.t) / 0.25), 0, 1)
    if a <= 0 then return end
    local o = look()
    local step = o.size * (ui:style("subtitle").line or 1.65)
    local high = o.size + (part.count - 1) * step
    local x, y = ui.width / 2, base - high
    local w = ui:size(l.text, o)
    -- Ein Hauch Dunkel dahinter, damit man es auch vor Schnee und Feuer lesen kann
    local dim, far = { 0, 0, 0, 0.34 * a }, o.size * 3.4
    ui:rect(x - w / 2 - far * 0.5, y - o.size * 1.9, w + far, high + o.size * 2.6, dim, far * 0.5, far)
    if S.options.background > 0 then
        local p = o.size * 0.7
        ui:rect(x - w / 2 - p * 1.6, y - p, w + p * 3.2, high + p * 2.1, { 0, 0, 0, S.options.background * a }, 4)
    end
    o.alpha, o.first, o.rows = a, part.first, part.count
    if l.quiet then o.alpha = a * 0.8 end
    ui:label(x, y, l.text, o)
    if S.options.names and l.who and l.who ~= "" then
        local size = ui:style("speaker").size * S.options.size
        ui:label(x, y - size * 2.1, l.who, { style = "speaker", size = size, color = l.color, align = 0.5, alpha = a })
    end
end

on_tick(function(_, real)
    for _, l in { now or false, faint or false } do
        if l then
            l.t += real
            if l.t >= l.secs then S.clear(l) end
        end
    end
end, -80)
on_draw(function()
    if not S.options.on then return end
    local l = now or faint
    if l then draw(l, 1080 - S.options.bottom - lift) end
end, 40)

return S
