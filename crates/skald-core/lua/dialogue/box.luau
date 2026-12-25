local U = require("skald/ui")
local M = require("skald/motion")
local D = require("skald/dialogue/core")
local choices = require("skald/dialogue/choices")
local subtitles = require("skald/subtitles")
local B = {
    options = {
        w = 1180,
        bottom = 48,
        rows = 3,
        portrait = 180,
        pace = 46,
        sound = "",
        volume = 0.25,
    },
}
local now, last, seen, asking = nil, nil, nil, false
local top = 0
D.options.auto = false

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
function B.rush(l)
    if l.quiet or l.at >= letters(l) then return false end
    l.at = letters(l)
    return true
end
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
    if now and l.hold and not asking and l.at >= letters(l) then
        local bob = math.sin(M.now * 6) * 3
        ui:icon("down", x + (if ui.rtl then 22 else w - 44), y + h - 38 + bob, 22, U.color.accent)
    end
    ui:pop()
end, 40)

choices.place = function() return { anchor = "bottom", margin = math.max(top, B.options.bottom) + 14, rise = 10 } end
D.display = B

return B
