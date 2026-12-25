-- Rechte Seite der Einstellungen: was die Option tut, was sie kostet, eine Vorschau.
local B = require("skald/menu/base")
local G = require("skald/glyphs")
local R = require("skald/menu/row")
local S = require("skald/ui/spoken")
local P = {}

-- Untertitel, wie sie im Spiel aussehen
function P.subtitle(x, y, w, a)
    local h = 150
    ui:gradient(x, y, w, h, { 0.20, 0.25, 0.30, a }, { 0.40, 0.36, 0.30, a }, true)
    ui:gradient(x, y + h * 0.55, w, h * 0.45, { 0.05, 0.06, 0.06, 0 }, { 0.03, 0.035, 0.04, a }, true)
    if not settings:get("access.subtitles") then return h end
    S.sample(x + w / 2, y + h - 38, B.say("speaker"), B.say("sample"), a, w - 50, 0.62)
    return h
end

-- Drei Zeichen auf Schwarz, das linke soll fast verschwinden
function P.brightness(x, y, w, a)
    local h = 170
    ui:rect(x, y, w, h, { 0, 0, 0, a }, 3)
    for i, v in { 0.0012, 0.006, 0.03 } do
        local cx, cy, r = x + w * (i - 0.5) / 3, y + h / 2, 34
        local c = { v, v, v, a }
        ui:ring(cx, cy, r, 5, 1, c)
        ui:line(cx, cy - r * 0.5, cx, cy + r * 0.5, 5, c)
        ui:line(cx - r * 0.5, cy, cx + r * 0.5, cy, 5, c)
    end
    return h + 22 + B.para(x, y + h + 22, B.say("bright_help"), 13.5, w, { a = a, color = "dim" })
end

-- Farben, die sich bei Farbfehlsichtigkeit gleichen
function P.colours(x, y, w, a)
    local list = {
        { 0.75, 0.12, 0.08 },
        { 0.22, 0.42, 0.07 },
        { 0.80, 0.42, 0.05 },
        { 0.55, 0.55, 0.10 },
        { 0.10, 0.25, 0.70 },
        { 0.42, 0.12, 0.55 },
    }
    local s = (w + 8) / #list
    for i, c in list do
        ui:rect(x + (i - 1) * s, y, s - 8, 86, { c[1], c[2], c[3], a }, 3)
    end
    return 86
end

-- Alle Knöpfe, wie sie im Spiel erscheinen
function P.glyphs(x, y, w, a)
    local rows = {
        { "South", "East", "West", "North", "DPadUp", "LeftStickRight" },
        { "LeftTrigger", "RightTrigger", "LeftTrigger2", "RightTrigger2", "Start" },
    }
    for i, r in rows do
        local at = x
        for _, n in r do
            at += G.draw(n, at, y + 24 + (i - 1) * 62, 46, a) + 14
        end
    end
    return 112
end

-- Vibration ausprobieren
function P.rumble(x, y, w, a, page)
    local k = settings:get("controls.vibration") / 100
    local t = B.t - (page.rumble or -9)
    if page.last_rumble ~= k then
        if page.last_rumble and k > 0 then
            input:rumble(1, 0.7, 0.25)
            page.rumble = B.t
        end
        page.last_rumble = k
    end
    for i = 0, 40 do
        local swing = math.sin(i * 1.4 + B.t * 60) * 26 * k * math.exp(-t * 5) + 3
        ui:rect(x + i * w / 41, y + 36 - math.abs(swing), w / 41 - 3, math.abs(swing) * 2, B.col("accent", 0.8 * a), 2)
    end
    return 72
end

local function cost(x, y, w, name, level, a)
    if level == 0 then return 0 end
    B.text(x, y, B.say(name), 14.5, { a = a, color = "dim", max = w - 150 })
    for i = 1, 3 do
        local lit = if level == 3 then "warn" else "accent"
        local c = if i <= level then B.col(lit, 0.9 * a) else B.col("text", 0.13 * a)
        ui:rect(x + w - 138 + (i - 1) * 47, y - 3, 42, 6, c, 2)
    end
    return 34
end

-- Gemessene Zeiten je Wert als kleine Balken. Was gerade gilt, ist hell
local function times(o, x, y, w, a)
    if not next(o.ms) or o.kind ~= "choice" then return 0 end
    local most, rows = 0.1, {}
    for _, v in o.values do
        local ms = o.ms[v.value]
        if ms then
            most = math.max(most, ms)
            table.insert(rows, { v, ms })
        end
    end
    for i, r in rows do
        local ry, here = y + (i - 1) * 25, r[1].value == o.value
        local style = { a = a, color = if here then "text" else "dim", max = 150 }
        B.text(x, ry, r[1].label, 13.5, style)
        local c = if here then B.col("accent", a) else B.col("text", a * 0.25)
        ui:rect(x + 164, ry - 2.5, math.max(2, (w - 270) * r[2] / most), 5, c, 2)
        B.text(x + w, ry, B.number(r[2], 0.1, "ms"), 13.5, { align = 1, a = a, color = style.color })
    end
    return #rows * 25 + 12
end

function P.draw(page, o, x, y, w, a)
    local z = B.zoom()
    B.text(x, y, o.label, 23 * z, { a = a, max = w })
    ui:rect(x, y + 27 * z, 46, 2, B.col("accent", 0.9 * a), 1)
    y += 56 * z
    y += B.para(x, y, o.help, 16 * z, w, { a = 0.9 * a, color = "dim" }) + 14
    if o.blocked == "needs" or o.blocked == "when" then
        y += B.para(x, y, B.say(o.blocked), 15 * z, w, { a = a, color = "warn" }) + 14
    end
    if o.preview and P[o.preview] then y += P[o.preview](x, y, w, a, page) + 30 end
    y += times(o, x, y, w, a)
    y += cost(x, y, w, "cost_gpu", o.gpu, a)
    y += cost(x, y, w, "cost_memory", o.memory, a)
    if o.chosen then
        local t = B.say("default") .. ": " .. R.value(o, o.default)
        B.text(x, y + 6, t, 14.5, { a = 0.8 * a, color = "dim", max = w })
        y += 34
    end
    return y
end

-- Kleine Anzeige unten rechts: Karte, Zeit, Auflösung, Speicher
function P.stats(x, y, w, a)
    local s = settings:stats()
    if s.fps <= 0 then return end
    local rows = { string.format("%s ms   %d fps", B.number(s.gpu_ms, 0.1), math.floor(s.fps + 0.5)) }
    if s.render[1] > 0 then
        local r, o = s.render, s.output
        local same = r[1] == o[1] and r[2] == o[2]
        local from = string.format("%d × %d", r[1], r[2])
        table.insert(rows, if same then from else string.format("%s  »  %d × %d", from, o[1], o[2]))
    end
    if s.memory_total > 0 then
        local used, all = B.number(s.memory / 1000, 0.1), B.number(s.memory_total / 1000, 0.1)
        table.insert(rows, string.format("%s / %s %s", used, all, B.say("memory_unit")))
        ui:rect(x, y + 98, w, 3, B.col("text", 0.12 * a), 1.5)
        ui:rect(x, y + 98, w * math.min(s.memory / s.memory_total, 1), 3, B.col("accent", 0.8 * a), 1.5)
    end
    if s.card ~= "" then B.text(x, y, s.card, 13, { a = 0.8 * a, color = "dim", max = w }) end
    for i, r in rows do
        B.text(x, y + i * 27, r, 14.5, { a = 0.9 * a, max = w })
    end
end

return P
