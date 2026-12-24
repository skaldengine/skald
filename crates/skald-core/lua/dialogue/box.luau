-- Gespräche im Fenster wie in Rollenspielen: Bild, Name, Buchstabe für Buchstabe, dann wartet es auf eine Taste.
--   require("skald/dialogue/box")
-- genügt, danach zeigt jedes Gespräch seine Zeilen so. Bild und Tonhöhe stehen in cast.toml: picture, pitch.
-- Nebenbei Gesagtes bleibt ein Untertitel. Aussehen: B.options, [box.talk] und [style.talk] in ui.toml, oder B.build
-- überschreiben.
local U = require("skald/ui")
local M = require("skald/motion")
local D = require("skald/dialogue/core")
local choices = require("skald/dialogue/choices")
local subtitles = require("skald/subtitles")
local B = {
    options = {
        w = 1180,
        bottom = 48, -- Abstand vom unteren Rand
        rows = 3, -- so viele Zeilen hat das Fenster mindestens
        portrait = 180,
        pace = 46, -- Buchstaben je Sekunde
        sound = "", -- kurzer Ton zu den Buchstaben, zum Beispiel "click"
        volume = 0.25,
    },
}
-- now: was gerade gesagt wird, last: was im Fenster stehen bleibt, bis die nächste Zeile kommt, seen: beim Ausblenden
local now, last, seen, asking = nil, nil, nil, false
local top = 0 -- so hoch reicht das Fenster, darüber stehen die Antworten
D.options.auto = false

-- Zeichen einer Zeile ohne Auszeichnung
local function letters(l)
    if l.lang ~= language.now then
        l.lang = language.now
        l.all = utf8.len(ui:plain(l.text)) or #l.text
    end
    return l.all
end
function B.show(l)
    if l.quiet then return subtitles.show(l) end
    l.t, l.at = 0, 0
    local c = D.cast_of(l.key or "")
    l.picture, l.pitch = c and c.picture, c and c.pitch or 1
    now, last = l, l
    return l
end
function B.clear(l)
    subtitles.clear(l)
    if not l or l == now then now = nil end
    if not l then last = nil end
end
-- Eine Taste, solange noch geschrieben wird, zeigt nur den Rest. true: mehr soll sie nicht bewirken
function B.rush(l)
    if l.quiet or l.at >= letters(l) then return false end
    l.at = letters(l)
    return true
end
-- Solange Antworten zur Wahl stehen, bleibt die Frage im Fenster
function B.ask(on)
    asking = on
    if on and last then last.at = letters(last) end
end

function B.build(l)
    local o = B.options
    local style = ui:style("talk")
    local text = U.column({ w = "grow", gap = 10, pad = { 0, 8, 0, 0 }, min_h = o.rows * style.size * style.line })
    if l.who ~= "" then
        text.min_h += 34
        table.insert(text, U.text(l.who, "speaker", { color = l.color, wrap = false }))
    end
    table.insert(text, U.text(l.text, "talk", { w = "grow", shown = math.floor(l.at) }))
    local n = U.themed("talk", { kind = "row", w = o.w, pad = { 20, 26 }, gap = 26, align = "start" })
    if l.picture then
        table.insert(n, U.image({ image = l.picture, w = o.portrait, h = o.portrait, radius = 6 }))
    end
    table.insert(n, text)
    return n
end
on("talk_end", function()
    now, last = nil, nil
end)
on_tick(function(_, real)
    local l = now
    if not l then return end
    l.t += real
    local was, all = l.at, letters(l)
    if was >= all then return end
    l.at = math.min(was + B.options.pace * real, all)
    -- Jeder dritte Buchstabe klingt, sonst wird ein Rattern daraus
    if B.options.sound ~= "" and not l.voiced and math.floor(l.at / 3) > math.floor(was / 3) then
        audio:play(B.options.sound, { vol = B.options.volume, pitch = l.pitch * rand(0.94, 1.06) })
    end
end, -79)
on_draw(function()
    local k = M.spring("dialogue.box", if D.active and last then 1 else 0, 14, 0)
    seen = last or seen
    local l = seen
    if not l or k < 0.01 then return end
    ui:push({ alpha = k, y = (1 - k) * 30 })
    local x, y, w, h = U.draw(B.build(l), { anchor = "bottom", margin = B.options.bottom, layer = "talk" })
    top = 1080 - y
    -- Fertig geschrieben: ein Zeichen, dass es auf eine Taste wartet
    if now and l.hold and not asking and l.at >= letters(l) then
        local bob = math.sin(M.now * 6) * 3
        ui:icon("down", x + (if ui.rtl then 22 else w - 44), y + h - 38 + bob, 22, U.color.accent)
    end
    ui:pop()
end, 40)

-- Die Antworten stehen über dem Fenster
choices.place = function() return { anchor = "bottom", margin = math.max(top, B.options.bottom) + 14, rise = 10 } end
D.display = B

return B
