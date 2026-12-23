-- Anzeigen eines Rennens: Platz, Runde, Zeiten, Ampel, Karte, falsche Richtung.
local H = {}
local say = require("skald/drive/hud").say
local WHITE, DIM = { 1, 1, 1, 0.95 }, { 1, 1, 1, 0.55 }
local GREEN, RED, GOLD = { 0.4, 0.95, 0.5, 1 }, { 1, 0.26, 0.18, 1 }, { 1, 0.78, 0.25, 1 }
local map, split = nil, nil

function H.time(t)
    if not t then return "–:––.–––" end
    return string.format("%d:%06.3f", t // 60, t % 60)
end
on("sector", function(e)
    split = { who = e.who, sector = e.sector, gap = e.gap, time = e.time, at = time.now }
end)

-- Umriss der Strecke einmal ausmessen
local function outline()
    local t = world:track()
    local list, lo, hi = {}, v3(1e9, 0, 1e9), v3(-1e9, 0, -1e9)
    local n = math.clamp(math.floor(t.length / 18), 40, 240)
    for i = 0, n do
        local p = world:track_at(t.length * i / n, 0)
        list[i + 1] = p
        lo, hi = vector.min(lo, p), vector.max(hi, p)
    end
    return { list = list, mid = (lo + hi) * 0.5, size = math.max(hi.x - lo.x, hi.z - lo.z, 1), closed = t.closed }
end
local function draw_map(race, x, y, size)
    map = map or outline()
    local k = size / map.size
    local at = function(p) return x + (p.x - map.mid.x) * k, y + (p.z - map.mid.z) * k end
    for _, l in { { 8, { 0, 0, 0, 0.45 } }, { 3.5, { 1, 1, 1, 0.85 } } } do
        for i = 1, #map.list - 1 do
            local ax, ay = at(map.list[i])
            local bx, by = at(map.list[i + 1])
            ui:line(ax, ay, bx, by, l[1], l[2])
        end
    end
    local list = race.order()
    for i = #list, 1, -1 do
        local e = list[i].car
        local px, py = at(e.pos)
        local own = e == race.player
        ui:ring(px, py, if own then 9 else 7, if own then 9 else 7, 1, if own then GOLD else { 0.25, 0.62, 1, 0.95 })
    end
end
function H.draw(race, o)
    o = o or {}
    local e = race.player
    if not (e and e.alive) then return end
    local c, list = e.car, race.order()
    local place = race.place(e)
    say(64, 128, tostring(place), { size = 96, color = WHITE, weight = 0.08 })
    local wide = ui:size(tostring(place), { font = "race", size = 96 })
    say(64 + wide + 12, 128, "/ " .. #list, { size = 34, color = DIM })
    say(64, 172, string.format("Lap %d / %d", clamp(c.lap, 1, race.laps), race.laps), { size = 26, color = WHITE })
    say(64, 206, H.time(if c.lap > 0 then c.lap_time else 0), { size = 26, color = WHITE })
    say(64, 236, "Best " .. H.time(c.best), { size = 19, color = DIM })
    -- Abstand am letzten Sektor
    if split and split.who == e and split.gap and time.now - split.at < 3 then
        local good = split.gap < 0
        local tint = if good then GREEN else RED
        local text = string.format("%+.3f", split.gap)
        say(ui.width / 2, 170, text, { size = 40, align = 0.5, color = tint, weight = 0.06 })
    end
    if o.list ~= false then
        for i, p in list do
            if i > 8 then break end
            local y = 280 + i * 30
            local own = p.car == e
            if own then ui:rect(56, y - 22, 262, 29, { 1, 1, 1, 0.14 }, 5) end
            say(66, y, tostring(i), { size = 19, color = if own then GOLD else DIM })
            say(98, y, (p.car.name:gsub("<", "<<")), { size = 19, color = WHITE })
            local laps = p.behind // world:track().length
            local gap = if i == 1
                then ""
                elseif laps > 0 then string.format("+%d L", laps)
                else string.format("+%.1f", p.gap)
            say(308, y, gap, { size = 19, align = 1, color = DIM })
        end
    end
    if o.map ~= false then draw_map(race, ui.width - 190, 190, 250) end
    if c.wrong_way then say(ui.width / 2, 330, "WRONG WAY", { size = 58, align = 0.5, color = RED, weight = 0.1 }) end
    if race.state == "countdown" or race.state == "grid" then
        for i = 1, 5 do
            local x = ui.width / 2 + (i - 3) * 78
            ui:ring(x, 250, 33, 33, 1, { 0.02, 0.02, 0.025, 0.8 })
            ui:ring(x, 250, 26, 26, 1, if i <= race.lights then RED else { 0.25, 0.05, 0.04, 0.9 })
        end
    elseif race.state == "racing" and race.clock < 1.2 then
        local tint = { 0.45, 1, 0.55, 1 - race.clock / 1.2 }
        say(ui.width / 2, 268, "GO", { size = 84, align = 0.5, color = tint, weight = 0.1 })
    end
end
return H
