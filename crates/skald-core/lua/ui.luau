-- Oberflächen aus Bausteinen, die sich selbst anordnen:
--   local U = require("skald/ui")
--   U.show("shop", function()
--       return U.column({ pad = 30, gap = 10, U.text("Shop", "title"), U.button("Leave", U.close) })
--   end, { modal = true })
-- Der Baum entsteht in jedem Bild neu, deshalb zeigt er immer den jetzigen Stand. Tasten: skald/ui/focus.
local L = require("skald/ui/layout")
local M = require("skald/motion")
local F = require("skald/ui/focus")
local look = ui:theme()
-- Farben und Kästen aus ui.toml: U.color.accent, U.theme.panel
local U = { motion = M, focus = F, scale = 1, theme = look.box, color = look.color }

-- Bausteine ------------------------------------------------------------------
for _, kind in { "row", "column", "stack", "grid", "scroll", "image", "icon", "rule", "bar", "space", "custom" } do
    U[kind] = function(n)
        n = n or {}
        n.kind = kind
        return n
    end
end
-- U.text("Hallo", "title", { align = "center" }) oder U.text({ text = "Hallo", style = "title" })
function U.text(t, style, more)
    local n = if type(t) == "table" then t else more or {}
    if type(t) ~= "table" then
        n.text = t
        n.style = style or n.style
    end
    n.kind = "text"
    return n
end
-- Füllt den Rest einer Zeile oder Spalte
function U.fill() return { kind = "space", w = "grow", h = "grow" } end

local function faded(c, a) return { c[1], c[2], c[3], c[4] * a } end
U.faded = faded
-- Der Akzent färbt auch, was gerade gewählt ist
local ACCENT = U.color.accent
local FOCUS = { fill = faded(ACCENT, 0.16), line = faded(ACCENT, 0.85), color = M.mix(ACCENT, { 1, 1, 1, 1 }, 0.6) }
local BUTTON = { pad = { 13, 26 }, fill = { 1, 1, 1, 0 }, edge = 1, line = { 1, 1, 1, 0.10 }, radius = 2 }
for k, v in U.theme.button or {} do
    BUTTON[k] = v
end
BUTTON.focus = FOCUS
U.theme.button = BUTTON
-- Was dem Baustein fehlt, kommt von [box.<name>] in ui.toml
local function themed(name, n)
    for k, v in U.theme[name] or error(`ui.toml has no [box.{name}]`, 3) do
        if n[k] == nil then n[k] = v end
    end
    return n
end
U.themed = themed
-- Ecke eines Kastens auf dem Schirm: U.corner("top right", w, h, abstand)
U.corner = L.anchor
function U.panel(n)
    n.kind = n.kind or "column"
    return themed("panel", n)
end
-- Knopf mit Text oder Kindern. f läuft beim Bestätigen
function U.button(text, f, n)
    n = themed("button", n or {})
    n.kind, n.on = "row", f
    if text then table.insert(n, 1, U.text(text, n.style or "button", { at = "center", tight = true })) end
    n.align = n.align or "center"
    return n
end
-- Taste mit Beschriftung, z. B. U.hint("use", "Talk")
function U.hint(action, text, style)
    return U.text("<key:" .. action .. "> " .. text, style or "small", { wrap = false })
end

-- Zeichnen -------------------------------------------------------------------
local paint
local function backdrop(n, x, y, w, h, k)
    local fill, line = n.fill, n.line
    if k > 0.001 and n.focus then
        if n.focus.fill then fill = M.mix(fill or faded(n.focus.fill, 0), n.focus.fill, k) end
        if n.focus.line then line = M.mix(line or faded(n.focus.line, 0), n.focus.line, k) end
    end
    if n.back then
        ui:image(n.back, x, y, w, h, { slice = n.slice, color = n.tint, radius = n.radius })
    end
    if n.fade then
        -- Läuft zum Ende hin aus, wie ein Lesezeichen
        local a, b = fill or { 0, 0, 0, 0 }, faded(fill or { 0, 0, 0, 0 }, 0)
        if ui.rtl then
            a, b = b, a
        end
        ui:gradient(x, y, w, h, a, b, false)
    elseif fill and fill[4] > 0.001 or line and (n.edge or 0) > 0 then
        ui:box(x, y, w, h, {
            fill = fill or { 0, 0, 0, 0 },
            radius = n.radius or 0,
            edge = n.edge or 0,
            line = line or { 1, 1, 1, 0 },
            soft = n.soft or 0,
        })
    end
end
local function leaf(n, x, y, w, h, color)
    local kind = n.kind
    if kind == "text" then
        local o = n._o
        local a = if n.align == "center" then 0.5 elseif n.align == "end" then 1 else 0
        o.max = if n.wrap == false then nil else math.max(w + 0.5, 1)
        o.align = if ui.rtl and not n.ltr then 1 - a else a
        o.color = n.color or color
        o.shown, o.alpha = n.shown, n.fade
        ui:label(x + w * o.align, y, tostring(n.text), o)
    elseif kind == "icon" then
        ui:icon(n.icon, x + (w - (n.size or 24)) / 2, y + (h - (n.size or 24)) / 2, n.size or 24, n.color or color)
    elseif kind == "image" then
        ui:image(n.image, x, y, w, h, { color = n.color, radius = n.radius, slice = n.slice, uv = n.uv })
    elseif kind == "rule" then
        ui:gradient(x, y, w / 2, h, faded(n.color or { 1, 1, 1, 0.3 }, 0), n.color or { 1, 1, 1, 0.3 }, false)
        ui:gradient(x + w / 2, y, w / 2, h, n.color or { 1, 1, 1, 0.3 }, faded(n.color or { 1, 1, 1, 0.3 }, 0), false)
    elseif kind == "bar" then
        local v = clamp(n.value or 0, 0, 1)
        ui:rect(x, y, w, h, n.fill or { 0, 0, 0, 0.5 }, h / 2)
        if v > 0 then ui:rect(x, y, math.max(w * v, h), h, n.color or ACCENT, h / 2) end
    elseif kind == "custom" then
        n.draw(x, y, w, h)
    end
end
-- key: Weg im Baum, damit Bewegung und Auswahl denselben Baustein wiederfinden
function paint(n, x, y, w, h, key, color)
    if n.hidden then return end
    key = if n.id then n._layer .. "/" .. n.id else key
    n._x, n._y, n._fw, n._fh = x, y, w, h
    local k = 0
    if n.on or n.focusable then
        F.add(key, n, x, y, w, h)
        k = M.spring(key .. "#focus", if F.is(key) then 1 else 0, 18, 0)
        if n.focus and n.focus.color then color = M.mix(n.color or color or { 1, 1, 1, 1 }, n.focus.color, k) end
    elseif n.color and n.kind ~= "bar" and n.kind ~= "rule" then
        color = n.color
    end
    local frames = 0
    if n.enter then
        local e = n.enter
        local t = M.ease(key .. "#enter", e.time or 0.35, e.delay)
        if t < 1 then
            local r = 1 - t
            ui:push({
                x = (e.x or 0) * r,
                y = (e.y or 0) * r,
                scale = 1 + ((e.scale or 1) - 1) * r,
                pivot = { x + w / 2, y + h / 2 },
                alpha = t,
            })
            frames += 1
        end
    end
    local grow = if k > 0.001 and n.focus then ((n.focus.scale or 1) - 1) * k else 0
    if n.alpha or n.turn or n.scale or n.dx or n.dy or grow ~= 0 then
        ui:push({
            x = n.dx or 0,
            y = n.dy or 0,
            alpha = n.alpha or 1,
            turn = n.turn or 0,
            scale = (n.scale or 1) + grow,
            pivot = { x + w / 2, y + h / 2 },
        })
        frames += 1
    end
    if n.kind ~= "bar" and n.kind ~= "text" then backdrop(n, x, y, w, h, k) end
    if n.kind == "scroll" then
        frames += F.scroll(key, n, x, y, w, h)
    elseif n.clip then
        ui:clip(x, y, w, h)
        frames += 1
    end
    local i = 0
    L.place(n, x, y - (n._scroll or 0), w, h, function(c, cx, cy, cw, ch)
        i += 1
        c._layer = n._layer
        paint(c, cx, cy, cw, ch, key .. "/" .. i, color)
    end)
    leaf(n, x, y, w, h, color)
    for _ = 1, frames do
        ui:pop()
    end
end
-- Einen Baum sofort zeichnen, für draw(). o: anchor, margin, x, y, w, layer
function U.draw(n, o)
    o = o or {}
    local K = U.scale * settings:get("access.text_size") / 100
    local room = (o.w or ui.width - (o.margin or 0) * 2) / K
    L.measure(n, room)
    local w, h = if type(n.w) == "string" then room else n._w, if n.h == "grow" then 1080 / K else n._h
    local x, y = L.anchor(o.anchor, w * K, h * K, o.margin)
    x, y = (o.x or 0) + x, (o.y or 0) + y
    n._layer = o.layer or "draw"
    if K == 1 then
        F.origin(0, 0, 1)
        paint(n, x, y, w, h, n._layer, n.color)
    else
        F.origin(x, y, K)
        ui:push({ x = x, y = y, scale = K })
        paint(n, 0, 0, w, h, n._layer, n.color)
        ui:pop()
    end
    return x, y, w * K, h * K
end

-- Ebenen ---------------------------------------------------------------------
-- show(name, build, o): build() gibt den Baum. o: modal (nimmt dem Spiel alle Tasten), pause (hält die Zeit an),
-- order, anchor, margin, x, y, w, dim (Abdunkeln dahinter), back (bei Zurück, sonst schließen), time (Blende)
local layers = {}
-- Wie viele Ebenen die Zeit anhalten, und wie schnell sie vor der ersten lief
local pausing, was = 0, 1

function U.show(name, build, o)
    local l = layers[name]
    if not l or l.leaving then
        F.forget(name)
        l = { name = name, k = if l then l.k else 0 }
        layers[name] = l
    end
    l.build, l.o, l.leaving = build, o or {}, false
    if l.o.pause and not l.pauses then
        if pausing == 0 then was = time.scale end
        l.pauses = true
        pausing += 1
        time.scale = 0
    end
    if l.o.modal then F.enter(name, l) end
    return l
end
function U.hide(name)
    local l = layers[name]
    if not l or l.leaving then return end
    l.leaving = true
    if l.pauses then
        l.pauses = false
        pausing -= 1
        if pausing == 0 then time.scale = was end
    end
    F.leave(name)
    if l.o.closed then l.o.closed() end
end
function U.shown(name) return layers[name] ~= nil and not layers[name].leaving end
-- Schließt die oberste Ebene, die die Tasten hat
function U.close()
    if F.top() then U.hide(F.top().name) end
end
-- Hat gerade eine Oberfläche die Tasten?
function U.busy() return F.top() ~= nil end
-- In go(): warten, bis die Ebene zu ist
function U.wait(name)
    while U.shown(name) do
        wait_real(0)
    end
end

on_tick(function(_, real) F.update(real, U) end, -50)
on_draw(function()
    local order = {}
    for _, l in layers do
        table.insert(order, l)
    end
    table.sort(order, function(a, b)
        local x, y = a.o.order or 0, b.o.order or 0
        return if x == y then a.name < b.name else x < y
    end)
    F.begin()
    for _, l in order do
        l.k = clamp(l.k + (if l.leaving then -1 else 1) * M.dt / math.max(l.o.time or 0.22, 1e-3), 0, 1)
        if l.k <= 0 and l.leaving then
            layers[l.name] = nil
            continue
        end
        -- Beim Ausblenden steht noch einmal der letzte Stand
        if not l.leaving then l.tree = l.build() end
        if l.tree then
            local a = smooth(l.k)
            if l.o.dim then ui:rect(0, 0, ui.width, 1080, { 0, 0, 0, l.o.dim * a }) end
            ui:push({ alpha = a, y = (1 - a) * (l.o.rise or 0) })
            F.layer(l.name)
            local o = l.o
            U.draw(l.tree, { anchor = o.anchor, margin = o.margin, x = o.x, y = o.y, w = o.w, layer = l.name })
            ui:pop()
        end
    end
    F.finish()
end, 50)

function U.screen(name, parts) return require("skald/ui/screen").open(name, parts) end

return U
