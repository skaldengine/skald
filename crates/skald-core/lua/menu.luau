-- Fertige Menüs: Einstellungen, Pause, Titel. Maus, Tastatur und Controller.
--   local menu = require("skald/menu")
--   menu.settings()                                        -- alles, was Engine und Spiel an Optionen haben
--   menu.pause()                                           -- hält das Spiel an: Weiter, Einstellungen, Verlassen
--   menu.title({ title = "…", items = { { "Beginnen", f } } }) -- das Spiel läuft dahinter weiter
--   menu.style({ accent = { 0.4, 0.8, 1 }, sounds = { move = "klick" } })
local B = require("skald/menu/base")
B.words = table.clone(require("skald/menu/words"))
local D = require("skald/menu/dialog")
local G = require("skald/glyphs")
local S = require("skald/menu/page")
local focus = require("skald/ui/focus")
local M = { words = B.words, glyphs = G, look = B.look }

function M.style(o)
    for k, v in o do
        if B.look[k] == nil then
            local known = {}
            for n in B.look do
                table.insert(known, n)
            end
            table.sort(known)
            error("menu.style: unknown key '" .. k .. "'. Known keys: " .. table.concat(known, ", "), 2)
        end
        B.look[k] = v
    end
end

-- Offen? Ein Spiel fragt damit, ob es selbst noch auf Tasten hören soll
function M.is_open() return #B.stack > 0 end
function M.close()
    while #B.stack > 0 do
        B.pop()
    end
end

-- In go(): warten, bis alle Menüs zu sind
function M.wait()
    while M.is_open() do
        wait_real(0)
    end
end

-- o: { tab = "graphics", tabs = { "graphics", "sound" }, live = bool, closed = f }, alles freiwillig
function M.settings(o) return S.open(o) end
local FIRST = { "game.language", "picture.brightness", "access.subtitles", "access.subtitle_size" }
function M.welcome(o)
    o = o or {}
    local keys = o.only or FIRST
    local function done()
        settings.fresh = false
        if o.closed then o.closed() end
    end
    if not (settings.fresh or o.always) or #S.pick(keys) == 0 then return done() end
    return S.open({ only = keys, title = o.title, live = o.live ~= false, by = o.by, closed = done })
end
-- Frage mit Knöpfen: { title, text, choices = { { "Ja", f }, { "Nein" } }, back = f, time = s }
function M.ask(o) return D.ask(o) end
-- Eine Liste zum Auswählen: { title, values = { { value, label, missing = Grund? }, … }, value, pick = f(value),
-- closed = f }. `values` darf sich ändern, während sie offen ist
function M.pick(o) return D.pick(o) end
-- Etwas eintippen: { title, text, value, keys = "1234567890.:", most = 40, done = f(text), back = f }
function M.enter(o) return require("skald/menu/entry").open(o) end

-- Eine Liste mit Einträgen { "Name", f, stay = bool }. f = "settings", "quit" oder "back" sind fertige Einträge
local function run(p, item)
    B.sound("ok")
    local f = item[2]
    if f == "settings" then
        S.open({ live = p.live })
    elseif f == "quit" then
        world:quit()
    else
        if not item.stay then B.pop(p) end
        if type(f) == "function" then f() end
    end
end

local function list(p, items)
    p.at, p.items, p.glow = 1, items, {}
    function p.update(n, dt)
        p.age = (p.age or 0) + dt
        if n.y ~= 0 and #items > 0 then
            p.at = (p.at - 1 + n.y) % #items + 1
            B.sound("move")
        end
        for i in items do
            p.glow[i] = damp(p.glow[i] or 0, if i == p.at then 1 else 0, 16, dt)
        end
        if n.ok and items[p.at] then
            run(p, items[p.at])
        elseif (n.back or n.pause) and p.can_close then
            B.sound("back")
            B.pop(p)
        end
    end
end

local function entries(p, x, y, size, a, align)
    local row = size * 2.35
    for i, it in p.items do
        local cy, g = y + (i - 1) * row, p.glow[i] or 0
        local w = ui:measure(it[1], size, size * 0.08)
        local left = x - w * align
        local pad = size * 1.3
        if g > 0.01 then
            local c, none = B.col("accent", 0.26 * a * g), B.col("accent", 0)
            if align == 0 then
                ui:gradient(left - pad, cy - row * 0.42, w + pad * 4, row * 0.84, c, none, false)
                ui:rect(left - pad, cy - row * 0.42, 3, row * 0.84, B.col("accent", a * g), 1)
            else
                ui:gradient(x - w / 2 - pad * 2, cy - row * 0.42, w / 2 + pad * 2, row * 0.84, none, c, false)
                ui:gradient(x, cy - row * 0.42, w / 2 + pad * 2, row * 0.84, c, none, false)
            end
        end
        local style = { a = a * (0.62 + 0.38 * g), align = align, spacing = 0.08 }
        B.text(x + (if align == 0 then g * 8 else 0), cy, it[1], size, style)
        B.spot(left - pad, cy - row / 2, w + pad * 2, row, {
            over = function() p.at = i end,
            click = function() run(p, it) end,
        })
    end
end

-- Wer das Menü geöffnet hat, wenn mehrere an diesem Bildschirm spielen
local function whose(p, x, y, a)
    local text = string.gsub(B.say("player"), "{n}", tostring(p.n or 1))
    local w = B.text(x, y, text, 15, { align = 0.5, a = a, color = "dim" })
    if p.color then ui:rect(x - w / 2 - 20, y - 5, 10, 10, { p.color[1], p.color[2], p.color[3], a }, 5) end
end

-- Pause. o: { title, items, more = { Einträge vor den Einstellungen }, restart = f, note, closed = f, live = bool,
-- by = Eintrag aus skald/players }
-- Mit `live` läuft das Spiel dahinter weiter, wie es muss, wenn andere mitspielen
function M.pause(o)
    o = o or {}
    local items = o.items
    if not items then
        items = { { B.say("resume"), "back" }, { B.say("settings"), "settings" }, { B.say("quit"), "quit" } }
        for i, it in o.more or {} do table.insert(items, i + 1, it) end
        if o.restart then table.insert(items, 2, { B.say("restart"), o.restart }) end
    end
    local p = { blur = 1, can_close = true, leave = o.closed, by = o.by, live = o.live }
    list(p, items)
    function p.draw(a)
        ui:rect(0, 0, ui.width, 1080, B.col("shade", 0.58 * a))
        local x = ui.width / 2
        local top = 540 - #items * 40
        B.text(x, top - 60, o.title or B.say("pause"), 46, { align = 0.5, a = a, spacing = 0.18, max = ui.width - 100 })
        ui:gradient(x - 170, top - 12, 170, 2, B.col("accent", 0), B.col("accent", 0.9 * a), false)
        ui:gradient(x, top - 12, 170, 2, B.col("accent", 0.9 * a), B.col("accent", 0), false)
        if o.by then whose(o.by, x, top + 14, a) end
        entries(p, x, top + 70, 24, a, 0.5)
        if o.note then
            B.text(x, top + 120 + #items * 57, o.note, 15, { align = 0.5, a = a, color = "dim", max = ui.width - 100 })
        end
        D.foot({ { "menu_ok", B.say("select") }, { "menu_back", B.say("back") } }, ui.width - 80, 1032, a)
    end
    return B.push(p)
end

local auto = nil
function M.on_pause(o)
    if o and o ~= true and type(o) ~= "table" and type(o) ~= "function" then
        error("menu.on_pause takes true, the options of menu.pause, or a function that returns them", 2)
    end
    auto = o
end
on_tick(function()
    if not auto or M.is_open() or not input:pressed("pause") then return end
    local top = focus.top()
    if top and top.l.o.back ~= false then return end
    local o = auto
    if type(o) == "function" then o = o() end
    if o then M.pause(if type(o) == "table" then o else nil) end
end, -900)

-- Titel. o: { title, sub, items, note, size }
function M.title(o)
    local p = { live = true }
    local items = o.items
    list(p, items)
    function p.draw(a)
        a *= smooth(((p.age or 0) - (o.delay or 0)) / 1.2)
        local x = math.max(90, ui.width * 0.085)
        ui:gradient(0, 0, ui.width * 0.62, 1080, B.col("shade", 0.80 * a), B.col("shade", 0), false)
        B.text(x, 380, o.title, o.size or 96, { a = a, spacing = 0.10, max = ui.width - x * 2 })
        ui:gradient(x + 4, 380 + (o.size or 96) * 0.86, 560, 2, B.col("accent", 0.9 * a), B.col("accent", 0), false)
        if o.sub then
            local style = { a = a, color = "accent", spacing = 0.12, max = ui.width - x * 2 }
            B.text(x + 3, 418 + (o.size or 96) * 0.86, o.sub, 21, style)
        end
        entries(p, x + 4, 640, 25, a, 0)
        if o.note then B.text(x + 4, 1032, o.note, 14, { a = 0.8 * a, color = "dim" }) end
        D.foot({ { "menu_ok", B.say("select") } }, ui.width - 80, 1032, a)
    end
    return B.push(p)
end

return M
