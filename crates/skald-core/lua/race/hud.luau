-- Anzeigen eines Rennens: Platz, Runde, Zeiten, Ampel, Karte, falsche Richtung.
local H = {}
local say = require("skald/drive/hud").say
local WHITE, DIM = { 1, 1, 1, 0.95 }, { 1, 1, 1, 0.55 }
local GREEN, RED, GOLD = { 0.4, 0.95, 0.5, 1 }, { 1, 0.26, 0.18, 1 }, { 1, 0.78, 0.25, 1 }
local BLUE, SHADE, ROAD = { 0.25, 0.62, 1, 0.95 }, { 0, 0, 0, 0.45 }, { 1, 1, 1, 0.85 }
local map, splits = nil, {}
-- Die Reihenfolge braucht jedes Bild eines geteilten Bildschirms, gerechnet wird sie einmal
local listed = { at = -1, list = {} }

function H.time(t)
    if not t then return "–:––.–––" end
    return string.format("%d:%06.3f", t // 60, t % 60)
end
on("sector", function(e)
    splits[e.who] = { sector = e.sector, gap = e.gap, time = e.time, at = time.now }
end)

-- Umriss der Strecke einmal ausmessen
local function outline()
    local t = world:track()
    local list, lo, hi = {}, v3(1e9, 1e9, 0), v3(-1e9, -1e9, 0)
    local n = math.clamp(math.floor(t.length / 18), 40, 240)
    for i = 0, n do
        local at = world:track_at(t.length * i / n, 0)
        local p = v3(at.x, at.z, 0)
        list[i + 1] = p
        lo, hi = vector.min(lo, p), vector.max(hi, p)
    end
    return { list = list, mid = (lo + hi) * 0.5, size = math.max(hi.x - lo.x, hi.y - lo.y, 1) }
end
local function draw_map(race, list, who, x, y, size)
    map = map or outline()
    local k = size / map.size
    local put = { x = x - map.mid.x * k, y = y - map.mid.y * k, scale = k }
    ui:lines(map.list, 8, SHADE, put)
    ui:lines(map.list, 3.5, ROAD, put)
    for i = #list, 1, -1 do
        local e = list[i].car
        local p, own = e.pos, e == who
        local r = if own then 9 else 7
        local tint = if own then GOLD elseif table.find(race.players, e) then GREEN else BLUE
        ui:ring(put.x + p.x * k, put.y + p.z * k, r, r, 1, tint)
    end
end
-- In der Pause steht die Uhr, ein Auto kann trotzdem verschwinden
local function fresh()
    if listed.at ~= time.now then return false end
    for _, p in listed.list do
        if not p.car.alive then return false end
    end
    return true
end
function H.draw(race, o, wide, high)
    o = o or {}
    wide = wide or ui.width
    local e = o.player or race.player
    if not (e and e.alive) then return end
    if not fresh() then listed = { at = time.now, list = race.order() } end
    local c, list = e.car, listed.list
    local mid, split = wide / 2, splits[e]
    local place = 0
    for i, p in list do
        if p.car == e then place = i end
    end
    -- Wer mitten im Rennen dazukam und kein Auto daraus bekam, hat keinen Platz
    local shown = if place > 0 then tostring(place) else "–"
    say(64, 128, shown, { size = 96, color = WHITE, weight = 0.08 })
    local digits = ui:size(shown, { font = "race", size = 96 })
    say(64 + digits + 12, 128, "/ " .. #list, { size = 34, color = DIM })
    say(64, 172, string.format("Lap %d / %d", clamp(c.lap, 1, race.laps), race.laps), { size = 26, color = WHITE })
    say(64, 206, H.time(if c.lap > 0 then c.lap_time else 0), { size = 26, color = WHITE })
    say(64, 236, "Best " .. H.time(c.best), { size = 19, color = DIM })
    -- Abstand zur besten Runde, die `race.ghost.save` unter diesem Namen behält
    local delta = o.delta and race.ghost.delta(o.delta, e)
    if delta then
        say(300, 236, string.format("%+.2f", delta), { size = 24, align = 1, color = if delta < 0 then GREEN else RED })
    end
    if o.strategy ~= false and (race.pit.rules or race.options and race.options.weather) and race.state == "racing" then
        for i, text in race.strategy.lines(e) do
            say(wide - 64, 340 + i * 28, text, { size = 20, align = 1, color = GOLD })
        end
    end
    -- Abstand am letzten Sektor
    if split and split.gap and time.now - split.at < 3 then
        local good = split.gap < 0
        local tint = if good then GREEN else RED
        local text = string.format("%+.3f", split.gap)
        say(mid, 170, text, { size = 40, align = 0.5, color = tint, weight = 0.06 })
    end
    -- Im geteilten Bild ist für die Liste kein Platz, außer jemand will sie
    if o.list or o.list == nil and not o.pane then
        local length = world:track().length
        for i, p in list do
            if i > 8 then break end
            local y = 280 + i * 30
            local own = p.car == e
            if own then ui:rect(56, y - 22, 262, 29, { 1, 1, 1, 0.14 }, 5) end
            say(66, y, tostring(i), { size = 19, color = if own then GOLD else DIM })
            local name = o.names and o.names[p.car.name] or p.car.name
            say(98, y, (name:gsub("<", "<<")), { size = 19, color = WHITE })
            local laps = p.behind // length
            local gap = if i == 1
                then ""
                elseif laps > 0 then string.format("+%d L", laps)
                else string.format("+%.1f", p.gap)
            say(308, y, gap, { size = 19, align = 1, color = DIM })
        end
    end
    if o.map ~= false then draw_map(race, list, e, wide - 190, 190, 250) end
    -- Boxengasse: was die Mannschaft noch tut, und wann es Zeit wird
    local pit = race.pit.see(e)
    if pit and pit.left then
        local left = string.format("%.1f", math.max(pit.left, 0))
        say(mid, 330, left, { size = 64, align = 0.5, color = WHITE, weight = 0.08 })
    elseif pit and pit.inside then
        local limit = string.format("PIT LANE %d", world:track().pit.speed * 3.6 + 0.5)
        say(mid, 330, limit, { size = 34, align = 0.5, color = WHITE })
    elseif pit and pit.why and race.state == "racing" then
        say(mid, 330, "BOX: " .. pit.why, { size = 30, align = 0.5, color = GOLD })
    end
    if c.wrong_way then say(mid, 330, "WRONG WAY", { size = 58, align = 0.5, color = RED, weight = 0.1 }) end
    if race.state == "countdown" or race.state == "grid" then
        for i = 1, 5 do
            local x = mid + (i - 3) * 78
            ui:ring(x, 250, 33, 33, 1, { 0.02, 0.02, 0.025, 0.8 })
            ui:ring(x, 250, 26, 26, 1, if i <= race.lights then RED else { 0.25, 0.05, 0.04, 0.9 })
        end
    elseif race.state == "racing" and race.clock < 1.2 then
        local tint = { 0.45, 1, 0.55, 1 - race.clock / 1.2 }
        say(mid, 268, "GO", { size = 84, align = 0.5, color = tint, weight = 0.1 })
    end
end
return H
