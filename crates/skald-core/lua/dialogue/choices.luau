-- Antworten zur Wahl: Liste unten im Bild, mit Zeit, wenn es eilt. Aussehen: C.row und C.box überschreiben.
local U = require("skald/ui")
local M = require("skald/motion")
local C = {}
local asked = nil
-- Wo sie stehen: Angaben für U.show
function C.place() return { anchor = "bottom", margin = 70 } end

local GOLD, PALE = { 0.95, 0.78, 0.46, 1 }, { 0.93, 0.92, 0.88, 0.92 }
-- Eine Antwort. e: text, old (schon gewählt), choice.tags
function C.row(e, i, pick)
    local tag = e.choice.tags.note
    return U.row({
        id = tostring(i),
        first = i == 1,
        on = pick,
        pad = { 9, 22 },
        gap = 14,
        align = "center",
        w = "grow",
        fill = { 0, 0, 0, 0 },
        color = if e.old then { 0.7, 0.7, 0.68, 0.75 } else PALE,
        fade = true,
        focus = { fill = { 0.95, 0.72, 0.36, 0.30 }, color = { 1, 0.94, 0.80, 1 } },
        enter = { x = -14, time = 0.28, delay = 0.05 * i },
        U.icon({ icon = "mark", size = 15, color = if e.old then { 1, 1, 1, 0.25 } else GOLD }),
        U.text(e.text, "choice", { w = "grow", at = "center" }),
        if tag
            then U.text(tr("choice." .. tag, nil, tag), "small", { color = GOLD, at = "center", wrap = false })
            else nil,
    })
end
function C.box(rows, left)
    local n = { w = 720, pad = { 18, 14 }, gap = 3 }
    for _, r in rows do
        table.insert(n, r)
    end
    if left then
        table.insert(n, 1, U.bar({ w = "grow", h = 3, value = left, color = GOLD, fill = { 1, 1, 1, 0.12 } }))
    end
    n.fill, n.radius, n.soft = { 0.012, 0.014, 0.018, 0.66 }, 24, 60
    return U.column(n)
end

-- Fragt und wartet, in go(). Gibt die Nummer zurück, nil = Zeit um
function C.ask(list, secs, talk)
    local a = { list = list, t = 0 }
    asked = a
    local o = C.place()
    o.modal, o.back, o.time = true, false, 0.18
    U.show("choices", function()
        local rows = {}
        for i, e in list do
            table.insert(rows, C.row(e, i, function() a.got = i end))
        end
        return C.box(rows, if secs then 1 - a.t / secs else nil)
    end, o)
    while not a.got and not a.gone do
        a.t += wait_real(0)
        if talk and talk.stopped then break end
        if secs and a.t >= secs then break end
    end
    -- Sonst fragt schon das nächste Gespräch
    if asked == a then
        U.hide("choices")
        asked = nil
    end
    return a.got
end
function C.open() return asked ~= nil end
function C.cancel() if asked then asked.gone = true end end
function C.list()
    local out = {}
    for i, e in asked and asked.list or {} do
        out[i] = e.text
    end
    return out
end
function C.pick(what)
    if not asked then return false end
    for i, e in asked.list do
        if i == what or type(what) == "string" and string.sub(e.text, 1, #what) == what then
            asked.got = i
            return true
        end
    end
    return false
end
C.motion = M

return C
