-- Kleine Fenster über einem Menü: eine Frage mit Knöpfen, eine Liste zum Auswählen.
local B = require("skald/menu/base")
local G = require("skald/glyphs")
local D = {}

local function box(x, y, w, h, a)
    ui:rect(0, 0, ui.width, 1080, B.col("shade", 0.62 * a))
    ui:rect(x - 14, y - 10, w + 28, h + 36, { 0, 0, 0, 0.55 * a }, 22, 26)
    ui:rect(x, y, w, h, B.col("shade", 0.97 * a, 1.9), B.look.round * 1.6)
    ui:frame(x, y, w, h, 1.5, B.col("accent", 0.35 * a), B.look.round * 1.6)
end
D.box = box

-- Frage. o: { title, text = string | function, choices = { { label, f }, … }, back = f?, time = s?, glyph }
-- Mit `time` gilt nach Ablauf die Antwort `back`
function D.ask(o)
    local p = { at = o.at or 1, t = 0, by = o.by }
    local function answer(f)
        B.pop(p)
        if f then f() end
    end
    function p.update(n, dt)
        p.t += dt
        if n.x ~= 0 then
            p.at = clamp(p.at + n.x, 1, #o.choices)
            B.sound("move")
        end
        if n.back or (o.time and p.t >= o.time) then
            B.sound("back")
            answer(o.back)
        elseif n.ok then
            B.sound("ok")
            answer(o.choices[p.at][2])
        end
    end
    function p.draw(a)
        local z = B.zoom()
        local w = math.min(860 * z, ui.width - 80)
        local text = if type(o.text) == "function" then o.text(p) else o.text or ""
        local rows = #ui:wrap(text, 18 * z, w - 120)
        local h = (190 + rows * 30) * z
        local x, y = (ui.width - w) / 2, (1080 - h) / 2 + 12 * (1 - a)
        box(x, y, w, h, a)
        B.text(ui.width / 2, y + 52 * z, o.title, 25 * z, { align = 0.5, a = a, max = w - 60 })
        for i, r in ui:wrap(text, 18 * z, w - 120) do
            B.text(ui.width / 2, y + (72 + i * 30) * z, r, 16.5 * z, { align = 0.5, a = a, color = "dim" })
        end
        if o.time then
            local k = 1 - p.t / o.time
            ui:rect(x + 8, y + h - 5, w - 16, 3, B.col("text", 0.10 * a), 1.5)
            ui:rect(x + 8, y + h - 5, (w - 16) * k, 3, B.col("accent", a), 1.5)
        end
        local bw = math.min(250 * z, (w - 80) / #o.choices - 16)
        local bx = ui.width / 2 - (#o.choices * (bw + 16) - 16) / 2
        for i, c in o.choices do
            local cx, cy = bx + (i - 1) * (bw + 16), y + h - 66 * z
            local on = i == p.at
            ui:rect(cx, cy, bw, 46 * z, if on then B.col("accent", a) else B.col("text", 0.08 * a), B.look.round)
            local o2 = { align = 0.5, a = a, color = if on then "shade" else "text", max = bw - 24, shadow = 0 }
            B.text(cx + bw / 2, cy + 23 * z, c[1], 17 * z, o2)
            B.spot(cx, cy, bw, 46 * z, {
                over = function() p.at = i end,
                click = function() answer(c[2]) end,
            })
        end
    end
    return B.push(p)
end

-- Liste. o: { title, values = { { value, label, missing? }, … }, value, pick = f(value), closed = f?,
-- back = f? } `back` nur, wenn jemand nichts wählte
function D.pick(o)
    local p = { at = 1, top = 0, leave = o.closed }
    for i, v in o.values do
        if v.value == o.value then p.at = i end
    end
    local SHOWN = 11
    local function choose(i)
        local v = o.values[i]
        if not v or v.missing then return end
        B.sound("ok")
        B.pop(p)
        o.pick(v.value)
    end
    function p.update(n)
        -- Die Liste darf sich ändern, während sie offen ist
        p.at = clamp(p.at, 1, #o.values)
        local d = n.y - n.wheel
        if d ~= 0 then
            p.at = clamp(p.at + (if d > 0 then math.ceil(d) else math.floor(d)), 1, #o.values)
            B.sound("move")
        end
        p.top = clamp(p.top, math.max(0, p.at - SHOWN + 1), math.max(0, p.at - 2))
        p.top = math.min(p.top, math.max(0, #o.values - SHOWN))
        if n.back then
            B.sound("back")
            B.pop(p)
            if o.back then o.back() end
        elseif n.ok then
            choose(p.at)
        end
    end
    function p.draw(a)
        local z = B.zoom()
        local count = math.min(#o.values, SHOWN)
        local row = 48 * z
        local w = math.min(700 * z, ui.width - 80)
        local h = 104 * z + count * row
        local x, y = (ui.width - w) / 2, (1080 - h) / 2 + 12 * (1 - a)
        box(x, y, w, h, a)
        B.text(x + 36, y + 44 * z, o.title, 21 * z, { a = a, max = w - 72 })
        for k = 1, count do
            local i = k + p.top
            local v = o.values[i]
            if not v then break end
            local ry = y + 80 * z + (k - 1) * row
            local on = i == p.at
            if on then
                ui:rect(x + 18, ry, w - 36, row - 4, B.col("accent", 0.16 * a), B.look.round)
                ui:rect(x + 18, ry + 8, 3, row - 20, B.col("accent", a), 1.5)
            end
            if v.value == o.value then
                ui:rect(x + 38, ry + row / 2 - 6, 8, 8, B.col("accent", a), 4)
            end
            local note = if v.missing then ui:measure(v.missing, 13 * z) + 20 else 0
            local va = if v.missing then 0.4 * a else a
            local style = { a = va, color = if on then "text" else "dim", max = w - 120 - note }
            B.text(x + 62, ry + row / 2 - 2, v.label, 18 * z, style)
            if v.missing then
                B.text(x + w - 36, ry + row / 2 - 2, v.missing, 13 * z, { align = 1, a = 0.8 * a, color = "dim" })
            end
            B.spot(x + 18, ry, w - 36, row, {
                over = function() p.at = i end,
                click = function() choose(i) end,
            })
        end
        if #o.values > SHOWN then D.bar(x + w - 10, y + 80 * z, count * row, p.top, SHOWN, #o.values, a) end
    end
    return B.push(p)
end

-- Rollbalken
function D.bar(x, y, h, top, shown, all, a)
    ui:rect(x, y, 3, h, B.col("text", 0.08 * a), 1.5)
    ui:rect(x, y + h * top / all, 3, h * shown / all, B.col("text", 0.4 * a), 1.5)
end

-- Fußzeile: { { "menu_ok", "Auswählen" }, … } von rechts nach links. Liefert, wie weit sie reicht
function D.foot(list, x, y, a)
    for i = #list, 1, -1 do
        local h = list[i]
        local name = G.of(h[1], B.device())
        if name then
            local w = ui:measure(h[2], 15, 0.6)
            x -= w
            B.text(x, y, h[2], 15, { a = 0.85 * a, color = "dim" })
            local gw = G.width(name, 30)
            x -= gw + 11
            G.draw(name, x, y, 30, a)
            if h[3] then
                B.spot(x - 6, y - 22, gw + w + 24, 44, { click = h[3] })
            end
            x -= 34
        end
    end
    return x
end

return D
