-- Teile, aus denen Tasche, Truhe, Händler, Werkstatt und Fähigkeiten bestehen, damit alle gleich aussehen und sich
-- gleich bedienen. Farben und Kästen kommen aus ui.toml. Auch für eigene Seiten gedacht, siehe docs/en/ui.md.
local U = require("skald/ui")
local F = U.focus
local C = U.color
local P = {}
local FOCUS = U.theme.button.focus

function P.count(n) return if n >= 10000 then `{math.floor(n / 1000)}k` else tostring(n) end
-- Farbe einer Seltenheit, nil = keine besondere
local tones = {}
function P.rare(name)
    if not name or name == "" then return nil end
    if tones[name] == nil then
        tones[name] = ui:has_style("rare_" .. name) and ui:style("rare_" .. name).color or false
    end
    return tones[name] or nil
end
-- Rahmen einer ganzen Seite: { title, tabs, note (rechts oben), hints = { { "menu_ok", "Take" }, … }, foot, w }
-- und der Inhalt an erster Stelle
function P.page(n)
    local head = U.row({ w = "grow", align = "center", gap = 20 })
    if n.tabs then table.insert(head, n.tabs) end
    if n.title then table.insert(head, U.text(n.title, "heading", { wrap = false })) end
    table.insert(head, U.fill())
    if n.note then table.insert(head, n.note) end
    local foot = U.row({ w = "grow", align = "center", gap = 28 })
    if n.foot then table.insert(foot, n.foot) end
    table.insert(foot, U.fill())
    for _, h in n.hints or {} do
        table.insert(foot, U.hint(h[1], h[2]))
    end
    return U.themed("page", {
        kind = "column",
        w = n.w or 1240,
        pad = { 32, 46 },
        gap = 22,
        color = C.text,
        head,
        U.rule({ w = "grow", thick = 1, color = U.faded(C.accent, 0.5) }),
        n[1],
        foot,
    })
end
-- Ein Fach. e: { id, icon, picture, count, rare, worn, mark = "text", off } oder nil für ein leeres.
-- o: { id, on, more, other, first, size, item }. Was `item` ist, gibt P.chosen(seite) zurück
function P.tile(e, o)
    o = o or {}
    local size = o.size or 84
    local n = U.themed("slot", { kind = "stack", w = o.w or size, h = size, clip = false })
    if not e then
        n.alpha = 0.45
        return n
    end
    n.id, n.on, n.more, n.other, n.first = o.id, o.on or function() end, o.more, o.other, o.first
    n.item, n.focus, n.stay = o.item or e.id, FOCUS, true
    local tone = P.rare(e.rare)
    if tone then n.line = U.faded(tone, 0.6) end
    local big = size * 0.52
    local color = if e.off then C.faint else tone or C.text
    if e.picture then
        local own = { image = e.picture, w = size - 14, h = size - 14, at = "center", valign = "center", radius = 3 }
        own.color = if e.off then { 1, 1, 1, 0.35 } else { 1, 1, 1, 1 }
        table.insert(n, U.image(own))
    else
        local icon = { icon = e.icon or "mark", size = big, at = "center", valign = "center", color = color }
        table.insert(n, U.icon(icon))
    end
    local text = e.mark or if (e.count or 1) > 1 then P.count(e.count) else nil
    if text then
        local small = { at = "end", valign = "end", wrap = false, size = 15, shadow = 1, color = C.text }
        table.insert(n, U.row({ at = "end", valign = "end", pad = { 0, 0, 7, 1 }, U.text(text, "small", small) }))
    end
    if e.worn then
        table.insert(n, U.column({ pad = 7, U.icon({ icon = "check", size = 15, color = C.accent }) }))
    elseif e.new then
        table.insert(n, U.column({ pad = 8, U.icon({ icon = "dot", size = 11, color = C.accent }) }))
    end
    return n
end
-- Regal aus Fächern, mit leeren bis `rows` Reihen voll sind. of(e) gibt die Angaben für P.tile
function P.shelf(list, cols, rows, of, size)
    size = size or 84
    local grid = { cols = cols, gap = 8, w = cols * (size + 8) - 8 }
    for _, e in list do
        local o = of(e)
        o.size = size
        table.insert(grid, P.tile(e, o))
    end
    for _ = #list + 1, math.max(rows, math.ceil(#list / cols)) * cols do
        table.insert(grid, P.tile(nil, { size = size }))
    end
    local high = rows * (size + 8) - 8
    return U.scroll({ w = grid.w + 12, h = high, U.grid(grid) })
end
-- Was auf dieser Seite gerade gewählt ist, auch während ein kleines Fenster darüberliegt
local last = {}
function P.chosen(page)
    local t = F.top()
    if t and t.name == page then
        local s = F.now()
        if s and s.node.item ~= nil then last[page] = s.node.item end
    end
    return last[page]
end
function P.forget(page) last[page] = nil end

-- Kleines Wertepaar in einer Zeile: Name links, Wert rechts, `delta` grün oder rot dahinter
function P.value(name, value, delta)
    local n = U.row({ w = "grow", gap = 10, U.text(name, "small", { color = C.dim, w = "grow" }) })
    table.insert(n, U.text(value, "small", { wrap = false }))
    if delta and math.abs(delta) > 1e-4 then
        local text = (if delta > 0 then "+" else "") .. P.number(delta)
        table.insert(n, U.text(text, "small", { wrap = false, color = if delta > 0 then C.good else C.bad }))
    end
    return n
end
function P.number(v) return if v == math.floor(v) then string.format("%d", v) else string.format("%.1f", v) end
-- Alles über ein Ding: Bild, Name, Art, Text, Werte im Vergleich mit dem, was man dort trägt
function P.about(id, pack)
    local B = require("skald/bag")
    local d = B.item(id)
    local out = {}
    if d.picture then
        table.insert(out, U.image({ image = d.picture, h = 180 }))
    else
        table.insert(out, U.icon({ icon = d.icon, size = 64, color = P.rare(d.rare) or C.accent }))
    end
    table.insert(out, U.text(B.name(id), "heading", { w = "grow", color = P.rare(d.rare) }))
    local kind = tr("ui.kind_" .. d.kind, nil, d.kind)
    if d.slot then kind ..= "  ·  " .. tr("ui.slot_" .. d.slot, nil, d.slot) end
    table.insert(out, U.text(kind, "caption", { w = "grow" }))
    if B.text(id) ~= "" then table.insert(out, U.text(B.text(id), "body", { size = 18, w = "grow" })) end
    local worn = d.slot and pack and pack.worn[d.slot]
    local other = if worn and worn ~= id then B.item(worn).stats else {}
    local names = {}
    for n in d.stats do
        table.insert(names, n)
    end
    for n in other do
        if d.stats[n] == nil then table.insert(names, n) end
    end
    table.sort(names)
    for _, n in names do
        local v = d.stats[n] or 0
        local delta = if worn and worn ~= id then v - (other[n] or 0) else nil
        table.insert(out, P.value(tr("ui.stat_" .. n, nil, n), P.number(v), delta))
    end
    if d.weight > 0 then table.insert(out, P.value(tr("ui.weight", nil, "Weight"), P.number(d.weight))) end
    if d.value > 0 then table.insert(out, P.value(tr("ui.value", nil, "Value"), P.number(d.value))) end
    return out
end
-- Spalte mit Einzelheiten rechts auf der Seite
function P.detail(rows, w, h)
    rows.w, rows.h, rows.gap = w, h, 12
    return U.scroll(rows)
end
-- Gewicht als Balken und das Geld
function P.load(pack)
    local B = require("skald/bag")
    local n = U.row({ gap = 14, align = "center" })
    local limit = pack:limit()
    if limit > 0 then
        local w = pack:weight()
        local color = if w > limit * 0.9 then C.bad else C.accent
        table.insert(n, U.icon({ icon = "weight", size = 20, color = C.dim }))
        table.insert(n, U.bar({ w = 180, h = 6, value = w / limit, color = color }))
        table.insert(n, U.text(`{P.number(w)} / {P.number(limit)}`, "small", { wrap = false }))
    end
    local money = B.rules.money
    if money then
        table.insert(n, U.icon({ icon = B.item(money).icon, size = 20, color = C.accent }))
        table.insert(n, U.text(P.count(pack:count(money)), "small", { wrap = false }))
    end
    return if #n > 0 then n else nil
end
-- Wie viele? Links und rechts ändern die Zahl, bei Bestätigen läuft f(zahl). `line(n)`: Zeile darunter, etwa der Preis
function P.amount(title, most, f, line, from)
    if most <= 1 then
        f(1)
        return
    end
    local n = from or most
    local step = function(by)
        -- Am Ende geht es von vorn weiter
        n = if n + by < 1 then most elseif n + by > most then 1 else n + by
    end
    local function build()
        local box = U.themed("page", {
            kind = "column",
            w = 460,
            pad = 34,
            gap = 20,
            align = "center",
            color = C.text,
            U.text(title, "heading", { w = "grow", align = "center" }),
            U.button(nil, function()
                U.hide("amount")
                f(n)
            end, {
                id = "amount",
                w = "grow",
                gap = 22,
                justify = "center",
                turned = step,
                -- Zehn auf einmal, Rücktaste und Nord auf alle
                more = function() n = math.min(n + 10, most) end,
                other = function() n = if n == most then 1 else most end,
                U.icon({ icon = "left", size = 20, at = "center" }),
                U.text(`{n} / {most}`, "button", { wrap = false, w = 150, align = "center" }),
                U.icon({ icon = "right", size = 20, at = "center" }),
            }),
        })
        if line then table.insert(box, U.text(line(n), "small", { w = "grow", align = "center" })) end
        table.insert(box, U.hint("menu_ok", tr("ui.ok", nil, "Confirm")))
        return box
    end
    U.show("amount", build, { modal = true, dim = 0.35, order = 40, time = 0.12 })
end
-- Ja oder nein: P.ask("Delete this?", "Delete", f)
function P.ask(text, yes, f)
    U.show("ask", function()
        local answer = function(ok)
            return function()
                U.hide("ask")
                if ok then f() end
            end
        end
        return U.themed("page", {
            kind = "column",
            w = 520,
            pad = 34,
            gap = 26,
            align = "center",
            color = C.text,
            U.text(text, "body", { w = "grow", align = "center" }),
            U.row({
                gap = 16,
                U.button(yes, answer(true), { id = "yes" }),
                U.button(tr("ui.cancel", nil, "Cancel"), answer(false), { id = "no", first = true }),
            }),
        })
    end, { modal = true, dim = 0.35, order = 40, time = 0.12 })
end
-- Warum etwas nicht ging, unten auf der Seite: P.refusal() ist der Text der letzten 2,5 s oder nil
local refused = nil
on("refused", function(e)
    if e.text ~= "" then refused = { text = e.text, at = U.motion.now } end
end)
function P.refusal()
    if not refused or U.motion.now - refused.at > 2.5 then return nil end
    return U.text(refused.text, "small", { color = C.bad, wrap = false })
end
-- Ohne offene Seite steht es unten im Bild
on_draw(function()
    if not refused or U.busy() then return end
    local t = U.motion.now - refused.at
    if t > 2.5 then return end
    local a = smooth(math.min(t / 0.15, (2.5 - t) / 0.4, 1))
    ui:label(ui.width / 2, 830, refused.text, { style = "small", align = 0.5, alpha = a, shadow = 1 })
end, 30)
function P.nothing(text, h)
    local n = { w = "grow", h = h or 600, justify = "center", align = "center" }
    n[1] = U.text(text, "body", { color = C.dim })
    return U.column(n)
end
-- Kleine Knöpfe in einer Reihe, einer ist an: { { "all", "All" }, … }
function P.choice(list, now, f, id)
    local n = U.row({ gap = 8 })
    for _, e in list do
        local on = e[1] == now
        table.insert(n, U.button(nil, function() f(e[1]) end, {
            id = id .. "_" .. e[1],
            pad = { 7, 14 },
            edge = 0,
            fill = if on then U.faded(C.accent, 0.14) else nil,
            U.text(e[2], "small", { wrap = false, color = if on then C.accent else C.dim }),
        }))
    end
    return n
end

return P
