-- Anzeigen, die zu jedem Spiel passen. Wer nichts über den Ort sagt, bekommt einen: Was in derselben Ecke steht,
-- rückt untereinander.
--   function draw()
--       board.bar(hero_k, { at = "bottom left", text = "Health" })
--       board.count(score.get("coins"), { at = "top right", icon = "star" })
--   end
local M = require("skald/motion")
local panes = require("skald/panes")
local B = {}
B.style = {
    color = { 0.97, 0.97, 0.95, 1 },
    dim = { 0.97, 0.97, 0.95, 0.6 },
    accent = { 0.98, 0.76, 0.34, 1 },
    bad = { 0.95, 0.30, 0.24, 1 },
    back = { 0.02, 0.025, 0.035, 0.55 },
    radius = 7,
    margin = 46,
    gap = 12,
}
local used, stamp = {}, -1
local banner, notes, pops = {}, {}, {}

local function fade(c, a) return { c[1], c[2], c[3], (c[4] or 1) * a } end
-- Linke obere Ecke für etwas mit dieser Größe
local function place(o, w, h, at)
    if stamp ~= M.now then
        stamp = M.now
        table.clear(used)
    end
    if o.x and o.y then return o.x, o.y end
    at = o.at or at
    -- Ohne `view` gilt das ganze Bild, auch wenn es geteilt ist
    local pane = o.view or 0
    local x, y, wide, high = 0, 0, ui.width, 1080
    if pane > 0 then
        x, y, wide, high = ui:view(pane)
    end
    local m = B.style.margin * (if high < 700 then 0.55 else 1)
    local key = at .. pane
    local down = used[key] or 0
    used[key] = down + h + B.style.gap
    local px = if at:find("left") then x + m elseif at:find("right") then x + wide - m - w else x + (wide - w) / 2
    local py = if at:find("top")
        then y + m + down
        elseif at:find("bottom") then y + high - m - h - down
        else y + (high - h) / 2 + down
    return o.x or px, o.y or py
end
B.place = place
local function text(x, y, t, size, align, color, a)
    ui:text(x, y + size * 0.36, t, { size = size, align = align, color = fade(color, a or 1), shadow = 0.7 })
end

-- Balken, k = 0 bis 1. Was verloren geht, bleibt kurz hell stehen
function B.bar(k, o)
    o = o or {}
    local w, h = o.w or 320, o.h or 14
    local head = if o.text then 26 else 0
    local x, y = place(o, w, h + head, "bottom left")
    local s = B.style
    if o.text then
        text(x, y + 9, o.text, 18, 0, s.color)
        if o.value then text(x + w, y + 9, tostring(o.value), 18, 1, s.dim) end
        y += head
    end
    k = clamp(k, 0, 1)
    local key = "board.bar" .. (o.key or `{math.floor(x)} {math.floor(y)}`)
    local slow = math.max(M.spring(key, k, 5), k)
    ui:rect(x - 3, y - 3, w + 6, h + 6, s.back, (h + 6) / 2)
    if slow > k + 0.002 then ui:rect(x, y, math.max(w * slow, h), h, { 1, 1, 1, 0.5 }, h / 2) end
    local c = o.color or (if o.low and k < o.low then s.bad else s.accent)
    if k > 0 then
        ui:rect(x, y, math.max(w * k, h), h, c, h / 2)
        ui:rect(x + h * 0.3, y + h * 0.18, math.max(w * k - h * 0.6, 0), h * 0.22, { 1, 1, 1, 0.28 }, h * 0.11)
    end
end
-- Zahl mit Zeichen. Sie hüpft, wenn sie sich ändert
local last = {}
function B.count(n, o)
    o = o or {}
    local t, size = tostring(n), o.size or 34
    local s = B.style
    local icon = if o.icon then size * 0.95 else 0
    local more = if o.text then ui:measure(o.text, 17) + 10 else 0
    local w = icon + 10 + ui:measure(t, size) + more
    local x, y = place(o, w, size, "top right")
    local key = "board.count" .. (o.key or o.icon or o.text or o.at or "") .. (o.view or "")
    if last[key] ~= n then
        if last[key] then M.forget(key) end
        last[key] = n
    end
    local pop = 1 + 0.3 * M.spring(key, 0, 9, 1)
    if o.icon then ui:icon(o.icon, x, y, size * 0.95, o.color or s.accent, 0.7) end
    ui:push({ x = 0, y = 0, pivot = { x + icon + 10, y + size / 2 }, scale = pop })
    text(x + icon + 10, y + size / 2, t, size, 0, s.color)
    ui:pop()
    if o.text then text(x + w, y + size / 2, o.text, 17, 1, s.dim) end
end
function B.hearts(n, most, o)
    o = o or {}
    local size = o.size or 34
    local x, y = place(o, most * (size + 6), size, "top left")
    for i = 1, most do
        local k = clamp(n - i + 1, 0, 1)
        local full = M.spring(`board.heart{o.key or ""}{o.view or ""}.{i}`, k, 12)
        local px = x + (i - 1) * (size + 6)
        ui:icon("heart", px, y, size, { 0, 0, 0, 0.45 }, 0.6)
        local s = size * (0.55 + 0.45 * full)
        if full < 0.02 then continue end
        ui:icon("heart", px + (size - s) / 2, y + (size - s) / 2, s, fade(o.color or B.style.bad, full))
    end
end
-- Große Uhr. Unter `low` Sekunden wird sie rot und klopft. bare: nur volle Sekunden, zum Herunterzählen
function B.clock(secs, o)
    o = o or {}
    local low = secs < (o.low or 10) and o.low ~= false
    local size = o.size or 44
    local t = if o.bare
        then tostring(math.ceil(secs))
        else require("skald/score").time(secs, o.digits or (if low then 1 else 0))
    -- Feste Breite, sonst wackelt die Zeit
    local w = ui:measure(t:gsub("%d", "0"), size)
    local x, y = place(o, w, size, "top")
    local beat = if low then 1 + 0.08 * math.max(1 - (1 - secs % 1) * 4, 0) else 1
    ui:push({ pivot = { x + w / 2, y + size / 2 }, scale = beat })
    text(x, y + size / 2, t, size, 0, if low then B.style.bad else B.style.color)
    ui:pop()
end
-- Fadenkreuz. spread: Öffnung in Punkten, hit: kurz nach einem Treffer true
function B.cross(o)
    o = o or {}
    local x, y, w, h = ui:view(o.view or 1)
    local mx, my = x + w / 2, y + h / 2
    local r = M.spring("board.cross" .. (o.view or 1), o.spread or 6, 24)
    local c, l = o.color or { 1, 1, 1, 0.9 }, o.size or 8
    local dark = { 0, 0, 0, 0.45 }
    for _, d in { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } } do
        local ax, ay = mx + d[1] * r, my + d[2] * r
        ui:line(ax, ay, ax + d[1] * l, ay + d[2] * l, 4, dark)
        ui:line(ax, ay, ax + d[1] * l, ay + d[2] * l, 2, c)
    end
    if o.dot ~= false then ui:rect(mx - 1.5, my - 1.5, 3, 3, c, 1.5) end
    if o.hit then
        for _, d in { { 1, 1 }, { -1, 1 }, { 1, -1 }, { -1, -1 } } do
            ui:line(mx + d[1] * 9, my + d[2] * 9, mx + d[1] * 17, my + d[2] * 17, 3, B.style.bad)
        end
    end
end
-- Zeilen { name, value, color }, für Ranglisten und Ergebnisse
function B.list(rows, o)
    o = o or {}
    local w, line, s = o.w or 420, 40, B.style
    local head = if o.title then 54 else 0
    local h = #rows * line + head + 24
    local x, y = place(o, w, h, "center")
    ui:rect(x, y, w, h, s.back, s.radius, 0)
    if o.title then text(x + w / 2, y + 36, o.title, 28, 0.5, s.accent) end
    for i, r in rows do
        local my = y + head + 12 + (i - 0.5) * line
        if r.mark then ui:rect(x + 8, my - line / 2 + 2, w - 16, line - 4, fade(s.accent, 0.18), 5) end
        if r.color then ui:rect(x + 20, my - 9, 6, 18, r.color, 3) end
        text(x + 38, my, tostring(r[1]), 21, 0, s.color)
        text(x + w - 22, my, tostring(r[2] or ""), 21, 1, s.color)
    end
end
-- Was die Tasten tun, und die eine, auf die es gerade ankommt: skald/board/keys
function B.keys(list, o) return require("skald/board/keys").row(list, o) end
function B.press(what, t, o) require("skald/board/keys").press(what, t, o) end
-- Große Schrift in der Mitte. Ohne `secs` 2 Sekunden
function B.banner(t, secs, o)
    o = o or {}
    banner[o.view or 0] = { text = t, small = o.small, color = o.color, t = 0, secs = secs or 2, view = o.view }
end
-- Kurze Mitteilung unten in der Mitte. Auf einem geteilten Bildschirm in jedem Bild oder nur in `view`
function B.note(t, secs, view) notes[view or 0] = { text = t, t = 0, secs = secs or 3, view = view } end
-- Zahl oder Wort, das von einem Ort der Welt aufsteigt: Schaden, Punkte, was jemand bekommt. o: color, size, secs
function B.pop(pos, t, o)
    o = o or {}
    -- Was zugleich am selben Ort steht, rückt höher
    local over = 0
    for _, p in pops do
        if p.t < 0.3 and vector.magnitude(p.pos - pos) < 0.4 then over += 1 end
    end
    table.insert(pops, { pos = pos, text = tostring(t), t = 0, o = o, secs = o.secs or 1.1, over = over })
end
local function show_pops()
    for i = #pops, 1, -1 do
        pops[i].t += M.dt
        if pops[i].t > pops[i].secs then table.remove(pops, i) end
    end
    if #pops == 0 then return end
    panes.each(function(v)
        for _, p in pops do
            local x, y, seen = ui:project(p.pos, v.n)
            if not seen then continue end
            local k = p.t / p.secs
            local size = (p.o.size or 30) * math.max(v.h / 1080, 0.7) * (1 + 0.5 * math.max(1 - p.t / 0.12, 0))
            local up = (1 - (1 - k) ^ 3) * 54 + p.over * size * 1.1
            text(x, y - up, p.text, size, 0.5, p.o.color or B.style.color, math.min((1 - k) * 3, 1))
        end
    end)
end

local function show_banner(key, b)
    b.t += M.dt
    -- Auch vorbei, wenn sein Bild weg ist, weil jemand ging
    if b.t > b.secs or (b.view or 1) > cam.views then
        banner[key] = nil
        return
    end
    local x, y, w, h = 0, 0, ui.width, 1080
    if b.view then
        x, y, w, h = ui:view(b.view)
    end
    local k = smooth(math.min(b.t / 0.22, (b.secs - b.t) / 0.3))
    local size = math.min(84 * h / 1080 + 12, w * 1.5 / math.max(#b.text, 6))
    local mx, my = x + w / 2, y + h * 0.34
    ui:push({ pivot = { mx, my }, scale = 1.25 - 0.25 * smooth(b.t / 0.3), alpha = k })
    local half = ui:measure(b.text, size) / 2 + 60
    ui:gradient(mx - half, my - size * 0.75, half, size * 1.5, { 0, 0, 0, 0 }, { 0, 0, 0, 0.35 }, false)
    ui:gradient(mx, my - size * 0.75, half, size * 1.5, { 0, 0, 0, 0.35 }, { 0, 0, 0, 0 }, false)
    text(mx, my, b.text, size, 0.5, b.color or B.style.color)
    if b.small then text(mx, my + size * 0.95, b.small, 24, 0.5, B.style.color, 0.85) end
    ui:pop()
end
on_draw(function()
    show_pops()
    for key, b in table.clone(banner) do
        show_banner(key, b)
    end
    for key, n in table.clone(notes) do
        n.t += M.dt
        if n.t > n.secs then notes[key] = nil end
    end
    panes.each(function(v)
        -- Was nur einen angeht, steht vor dem, was alle lesen
        local n = notes[v.n] or notes[0]
        if not n then return end
        local k = smooth(math.min(n.t / 0.2, (n.secs - n.t) / 0.4))
        local w = ui:measure(n.text, 22) + 44
        local x, y = v.x + v.w / 2, v.y + v.h - 150 * math.max(v.h / 1080, 0.7) - 8 * k
        ui:rect(x - w / 2, y, w, 46, fade(B.style.back, k), 23, 4)
        text(x, y + 23, n.text, 22, 0.5, B.style.color, k)
    end)
end, 15)

return B
