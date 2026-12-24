-- Zustände der eigenen Figur: Gift, Brand, Stärkung. Was sie bewirken, steht in buffs.toml, gerechnet wird in
-- skald/ability. Hier: anlegen aus Texten (`use = "status('regen')"`), anzeigen, und mit dem Spielstand behalten.
local ability = require("skald/ability")
local desc = require("skald/ability/desc")
local logic = require("skald/logic")
local whose = require("skald/whose")
local U = require("skald/ui")
local M = require("skald/motion")
local C = U.color
-- x, y: Mitte des ersten Zeichens, y vom unteren Rand. `size`: Durchmesser
local S = { shown = true, x = 84, y = 118, size = 46 }
-- Wen die Anzeige meint, und was der Server geschickt hat
local figure, far = nil, nil
-- Zustand → so lange lief er höchstens, für den Ring
local full = setmetatable({}, { __mode = "k" })

local function put(e)
    local out = {}
    for _, b in ability.of(e).s.buffs do
        table.insert(out, { id = b.name, left = b.left, stacks = b.stacks })
    end
    return out
end
S.pack = put
-- Die Figur, um deren Zustände es geht: S.show(hero). Bringt zurück, was im Spielstand stand
function S.show(e)
    local new = figure ~= e
    figure = e
    if not new then return end
    for _, b in store._status or {} do
        if pcall(desc.buff, b.id) then S.add(b.id, if b.left > 0 then b.left else nil, e, b.stacks) end
    end
end
-- Wen ein Text meint: im Netz die Figur dessen, für den er gerade läuft
local function target(e) return e or whose.now == "" and figure or whose.figure(whose.now) end
-- secs: statt der Dauer aus buffs.toml
function S.add(name, secs, e, stacks)
    e = target(e)
    if not e or not e.alive then return end
    ability.of(e):buff(name, { secs = secs, stacks = stacks })
end
-- Ein Zustand oder alle mit diesem Kennwort
function S.cure(what, e)
    e = target(e)
    if not e then return end
    local u = ability.of(e)
    u:unbuff(what)
    u:cleanse(what)
end
function S.has(what, e)
    e = target(e)
    return e ~= nil and ability.of(e):has(what)
end
-- S.stat("speed", 4): der Wert mit allem, was gerade wirkt
function S.stat(name, base, e)
    e = target(e)
    return if e then ability.of(e):stat(name, base) else base
end
logic.add("status", function(name, secs) S.add(name, secs) end)
logic.add("cure", function(what) S.cure(what) end)
logic.add("suffers", function(what) return S.has(what) end)

local function look(name)
    local d = desc.states[name] or desc.buff(name)
    local bad = table.find(d.tags, "bad") ~= nil
    local icon = if d.icon ~= "" and ui:has_icon(d.icon) then d.icon
        elseif table.find(d.tags, "fire") then "flame"
        elseif bad then "drop"
        else "plus"
    return tr("buff." .. name, nil, if d.title ~= "" then d.title else name), icon, bad
end
-- { id, name, icon, bad, left (0 = bis man es wegnimmt), share, stacks }
function S.list(e)
    local out = {}
    local from = far
    if not from then
        e = e or figure
        if not e or not e.alive then return out end
        from = ability.of(e).s.buffs
    end
    for _, b in from do
        local id = b.name or b.id
        local name, icon, bad = look(id)
        full[b] = math.max(full[b] or 0, b.left)
        table.insert(out, {
            id = id, name = name, icon = icon, bad = bad, left = b.left, stacks = b.stacks,
            share = if full[b] > 0 then b.left / full[b] else 1,
        })
    end
    return out
end
-- Vom Server: { { id, left, stacks }, … }
function S.take(list) far = list end

on_tick(function(dt)
    for i = #(far or {}), 1, -1 do
        local b = far[i]
        if b.left > 0 then
            b.left -= dt
            if b.left <= 0 then table.remove(far, i) end
        end
    end
    -- Rechnet das Spiel die Fähigkeiten schon selbst, geschieht hier nichts
    local theirs = ability.at
    if theirs and time.now - theirs < 0.25 then return end
    ability.update(dt)
    ability.at = theirs
end, 80)
local function keep()
    if figure and figure.alive then store._status = put(figure) end
end
on("saving", keep)
on("_leaving", keep)

local fresh = {}
on("buff", function(e)
    if e.on and e.u.e == figure then fresh[e.name] = M.now end
end)
on_draw(function()
    if not S.shown then return end
    local a = M.spring("status", if U.busy() then 0 else 1, 10) * world.fade
    if a < 0.01 then return end
    local r = S.size / 2
    local x, y = S.x, 1080 - S.y
    for _, b in S.list() do
        local tone = if b.bad then C.bad else C.good
        local k = M.ease("status." .. b.id, 0.3)
        -- Kurz vor dem Ende blinkt es
        local blink = if b.left > 0 and b.left < 3 then 0.6 + 0.4 * math.cos(b.left * 8) else 1
        ui:push({ pivot = { x, y }, scale = 0.6 + 0.4 * k, alpha = a * k * blink })
        ui:box(x - r, y - r, r * 2, r * 2, { fill = { 0.02, 0.022, 0.028, 0.72 }, radius = r })
        ui:ring(x, y, r, 3, 1, U.faded(tone, 0.22))
        ui:ring(x, y, r, 3, b.share, tone)
        ui:icon(b.icon, x - r * 0.52, y - r * 0.52, r * 1.04, tone)
        if b.stacks > 1 then
            ui:label(x + r * 0.7, y + r * 0.35, "×" .. b.stacks, { style = "small", size = 13, shadow = 1 })
        end
        ui:pop()
        local since = M.now - (fresh[b.id] or -99)
        if since < 2.4 then
            local t = smooth(math.min(since / 0.2, (2.4 - since) / 0.5, 1)) * a
            ui:label(x, y - r - 24, b.name, { style = "small", size = 14, align = 0.5, alpha = t, shadow = 1 })
        end
        x += S.size + 14
    end
end, 22)

return S
