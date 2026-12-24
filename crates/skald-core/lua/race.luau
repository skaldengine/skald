-- Rennen: Aufstellung, Ampel, Plätze, Ergebnis und Meisterschaft. Runden und Zeiten zählt das Programm selbst.
local R = {
    state = "none", laps = 3, clock = 0, lights = 0,
    ghost = require("skald/race/ghost"), pit = require("skald/race/pit"),
    replay = require("skald/race/replay"),
    strategy = require("skald/race/strategy"), sky = require("skald/race/sky"),
}
local cars, done = {}, {}
-- Dazugestellte Gegner, und Autos, deren Fahrer das Rennen angestellt hat und nicht das Spiel
local extra, lent = {}, {}
-- Wie die Fahrer des Spiels fuhren, bevor sie im Ziel waren
local moods = {}
-- So rollt aus, wer im Ziel ist
local HOME = { level = 0.4, pace = 22, mistakes = 0 }
-- Sekunden seit dem Beginn von `state`, und wie lange die fünf Lichter stehen
local since, hold = 0, nil

local function thing(x)
    local e = if type(x) == "string" then world:find(x) else x
    assert(e and e.car, "race.start: " .. tostring(x) .. " is not a car")
    return e
end
-- Vorn ist, wer fertig ist, dann wer weiter gefahren ist
local function ahead(a, b)
    local x, y = done[a], done[b]
    if x and y then return x.time < y.time end
    if x or y then return x ~= nil end
    return a.car.total > b.car.total
end

-- Alles, was `race.start` liest. Ein Tippfehler bliebe sonst unbemerkt
local KNOWN = {
    "cars", "player", "players", "rivals", "makes", "paints", "names", "last", "level", "laps", "grid", "countdown",
    "rolling", "watch", "wear", "pits", "replay", "on_start", "on_finish", "order", "damage", "weather",
}
local function read(o)
    if type(o) ~= "table" then error("race.start needs a table: race.start{ laps = 3 }", 3) end
    for k in o do
        if not table.find(KNOWN, k) then print(`race.start has no option '{k}', it is ignored. See racing.md`) end
    end
end

-- Das vorige Rennen aufräumen, auch wenn es noch läuft
local function clear(o)
    -- Das Auto von jemandem, der ging, bleibt, wenn das neue Rennen es wieder nennt
    local named = {}
    for _, list in { o.cars or {}, o.players or {}, { o.player or "player" } } do
        for _, x in list do
            local e = if type(x) == "string" then world:find(x) else x
            if e then named[e] = true end
        end
    end
    for _, e in extra do
        if not e.alive then continue end
        if named[e] then e.car.driver = nil else e:remove() end
    end
    for e, mood in moods do
        if e.alive and e.car.driver then e.car.driver = mood end
    end
    for e in lent do
        if e.alive then e.car.driver = nil end
    end
    -- Wer nicht wieder mitfährt, bliebe sonst auf der Aufstellung oder an der Box stehen
    for _, e in cars do
        if e.alive then e.car.held = false end
    end
    cars, done, extra, lent, moods = {}, {}, {}, {}, {}
end

function R.start(o)
    read(o)
    R.replay.stop()
    local track = assert(world:track(), "race.start needs a track: set track in the scene")
    clear(o)
    R.laps, R.clock, R.lights, R.options = o.laps or 3, 0, 0, o
    for _, x in o.cars or o.players or { "player" } do
        table.insert(cars, thing(x))
    end
    -- Gegner dazu: dieselben Autos reihum, oder die aus `makes`
    assert(#cars > 0 or o.makes and #o.makes > 0, "race.start: `cars` is empty, and there are no `makes` for rivals")
    local makes = if o.makes and #o.makes > 0 then o.makes else { cars[1].car.make }
    for i = 1, o.rivals or 0 do
        local paint = o.paints and o.paints[(i - 1) % #o.paints + 1]
        local make = makes[(i - 1) % #makes + 1]
        local name = o.names and o.names[i] or "rival " .. i
        local e = world:spawn({ name = name, car = make, paint = paint, tags = { "car" } })
        table.insert(cars, e)
        table.insert(extra, e)
    end
    local level = o.level or 0.8
    local own = {}
    for _, x in o.players or { o.player or cars[1] } do
        local e = thing(x)
        table.insert(own, e)
        if not table.find(cars, e) then table.insert(cars, e) end
    end
    -- Die Spieler beginnen hinten, wenn niemand etwas anderes sagt
    if o.last ~= false and (o.rivals or 0) > 0 and not o.order then
        for _, e in own do
            table.remove(cars, table.find(cars, e))
            table.insert(cars, e)
        end
    end
    local slots = track.slots
    assert(#cars <= slots, "race.start: " .. #cars .. " cars, but the grid of the track has " .. slots .. " slots")
    for i, e in cars do
        local c = e.car
        c:repair()
        c:grid(i)
        c.thirst = o.wear or 1
        if o.damage then c.frail = o.damage end
        c.held = not o.rolling
        if o.watch or not table.find(own, e) then
            local better = level + (#cars / 2 - i) * 0.012 + rand(-0.02, 0.02)
            if not c.driver then
                local brave, mistakes = rand(0.3, 0.8), 0.15 * (1.1 - level) + 0.02
                c.driver, lent[e] = { level = clamp(better, 0, 1.1), brave = brave, mistakes = mistakes }, true
            end
        elseif c.driver then
            -- Den, der ihn nach dem letzten Ziel ausrollen ließ
            c.driver = nil
        end
    end
    R.pit.start(cars, o.pits)
    R.sky.start(o.weather, R.laps)
    if o.replay then R.replay.record(cars, o.replay) else R.replay.forget() end
    R.players, R.player, R.state = own, own[1], "grid"
    since, hold = 0, nil
end

-- Von der Aufstellung bis zum Start. Ohne `wait`, damit ein Netz mit `rollback` es zurückdrehen kann
local function count(dt)
    local o = R.options
    since += dt
    if R.state == "grid" then
        if since < (o.grid or 1.5) then return end
        R.state, since = "countdown", 0
    end
    -- Fünf Lichter gehen an, dann alle aus. Wie lange sie stehen, weiß niemand vorher
    local n = o.countdown or 3
    while R.lights < 5 and since >= R.lights * n / 5 do
        R.lights += 1
        audio:play("synth:wood", { vol = 0.35, values = { 0.4, 1.8, 0.1, 0 } })
    end
    if since < n then return end
    hold = hold or rand(0.3, 1.4)
    if since < n + hold then return end
    for _, e in cars do
        if e.alive then e.car.held = false end
    end
    R.lights, R.state, R.clock = 0, "racing", 0
    audio:play("synth:metal", { vol = 0.4, values = { 0.6, 1.7, 0.2, 0 } })
    if o.on_start then go(o.on_start) end
end
-- Zu Ende ist es, wenn alle Menschen im Ziel sind
local function finish()
    for _, e in R.players do
        if e.alive and not done[e] then return false end
    end
    R.state = "finished"
    if R.options.on_finish then go(function() R.options.on_finish(R.results()) end) end
    return true
end

on("lap", function(e)
    -- Auch wer nach dem letzten Menschen ankommt, bekommt noch seine Zeit
    if R.state ~= "racing" and R.state ~= "finished" or not table.find(cars, e.who) or done[e.who] then return end
    if not e.who.alive then return end
    local c = e.who.car
    -- Wer nach dem Sieger ins Ziel kommt, ist fertig, egal in welcher Runde
    local first = next(done) ~= nil
    if e.lap >= R.laps or first then
        done[e.who] = { time = R.clock + (R.laps - e.lap) * 1e4, clock = R.clock, laps = e.lap, best = c.best }
        if c.driver then
            local d = c.driver
            moods[e.who] = c.driver
            d.pace = 28
            c.driver = d
        end
        emit("race_finish", { who = e.who, place = R.place(e.who), time = R.clock })
        if not table.find(R.players, e.who) then return end
        if not finish() and not c.driver then
            -- Andere fahren noch: Der Computer bringt das Auto aus dem Weg
            c.driver, lent[e.who] = table.clone(HOME), true
        end
    end
end)
-- Wessen Auto verschwand, auf den wartet niemand
local function missing()
    local n = #R.players
    for i = n, 1, -1 do
        if not R.players[i].alive then table.remove(R.players, i) end
    end
    if #R.players == n then return end
    R.player = R.players[1]
    if #R.players > 0 then finish() end
end
on_tick(function(dt)
    -- Während der Wiederholung steht das Rennen
    if R.replay.on then return R.replay.step(dt) end
    R.replay.watch(dt)
    if R.state == "racing" or R.state == "finished" then
        R.clock += dt
        if R.state == "racing" then missing() end
        R.pit.step(dt, R.laps, R.state == "racing")
        R.sky.step(cars, dt)
    elseif R.state ~= "none" then
        count(dt)
    end
end)

function R.order()
    local list = table.clone(cars)
    for i = #list, 1, -1 do
        if not list[i].alive then table.remove(list, i) end
    end
    table.sort(list, ahead)
    local out, lead = {}, list[1] and list[1].car
    for i, e in list do
        local c, d = e.car, done[e]
        local behind = lead.total - c.total
        out[i] = {
            car = e, place = i, lap = math.min(c.lap, R.laps), best = c.best, last = c.last, done = d ~= nil,
            time = d and d.clock,
            -- Sekunden: so lange braucht er bei seinem Tempo bis dorthin, wo der Erste ist
            gap = if d and done[list[1]] then d.clock - done[list[1]].clock else behind / math.max(c.speed, 15),
            behind = behind,
        }
    end
    return out
end
function R.results()
    return R.order()
end
function R.place(e)
    for _, p in R.order() do
        if p.car == e then return p.place end
    end
    return 0
end
function R.hud(o)
    if R.replay.on then
        -- Sie läuft nur im ersten Bild
        if not (o and o.pane and o.pane > 1) then R.replay.hud() end
        return
    end
    local hud = require("skald/race/hud")
    if not (o and o.pane) then return hud.draw(R, o) end
    require("skald/drive/hud").pane(o.pane, function(wide, high) hud.draw(R, o, wide, high) end)
end

-- Ein Mensch geht, der Computer fährt für ihn weiter. false: Er fuhr gar nicht mit
function R.leave(e)
    local i = R.players and table.find(R.players, e)
    if not i then return false end
    table.remove(R.players, i)
    R.player = R.players[1]
    if e.alive then
        if not done[e] then
            e.car.driver = { level = R.options.level or 0.8 }
        elseif not e.car.driver then
            e.car.driver = table.clone(HOME)
        end
        -- Stand er gerade an der Box, hält ihn sonst niemand mehr fest, und niemand lässt ihn los
        if R.state == "racing" then e.car.held = false end
    end
    table.insert(extra, e)
    if R.state == "racing" and #R.players > 0 then finish() end
    return true
end
-- Ein Mensch kommt mitten im Rennen: Er bekommt das beste Auto, das noch der Computer fährt. nil, wenn es keins gibt
function R.take()
    if R.state == "none" or R.state == "finished" then return nil end
    for _, p in R.order() do
        if not p.done and p.car.car.driver and not table.find(R.players, p.car) then
            p.car.car.driver = nil
            table.insert(R.players, p.car)
            local k = table.find(extra, p.car)
            if k then table.remove(extra, k) end
            R.player = R.player or p.car
            return p.car
        end
    end
    return nil
end

-- Meisterschaft: mehrere Rennen, Punkte bleiben in `store`
function R.cup(o) return require("skald/race/cup")(o) end
return R
