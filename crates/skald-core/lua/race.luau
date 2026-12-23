-- Rennen: Aufstellung, Ampel, Plätze, Ergebnis und Meisterschaft. Runden und Zeiten zählt das Programm selbst.
local R = { state = "none", laps = 3, clock = 0, lights = 0, ghost = require("skald/race/ghost") }
local cars, done, points = {}, {}, { 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 }
local extra = {}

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

function R.start(o)
    local track = assert(world:track(), "race.start needs a track: set track in the scene")
    for _, e in extra do
        if e.alive then e:remove() end
    end
    cars, done, extra = {}, {}, {}
    R.laps, R.clock, R.lights, R.options = o.laps or 3, 0, 0, o
    for _, x in o.cars or { "player" } do
        table.insert(cars, thing(x))
    end
    -- Gegner dazu: dieselben Autos reihum, oder die aus `makes`
    local makes = o.makes or { cars[1].car.make }
    for i = 1, o.rivals or 0 do
        local paint = o.paints and o.paints[(i - 1) % #o.paints + 1]
        local e = world:spawn({ name = "rival " .. i, car = makes[(i - 1) % #makes + 1], paint = paint })
        table.insert(cars, e)
        table.insert(extra, e)
    end
    local level = o.level or 0.8
    local own = o.player or cars[1]
    -- Der Spieler beginnt hinten, wenn niemand etwas anderes sagt
    if o.last ~= false and (o.rivals or 0) > 0 and not o.order then
        table.remove(cars, 1)
        table.insert(cars, own)
    end
    local slots = track.slots
    assert(#cars <= slots, "race.start: " .. #cars .. " cars, but the grid of the track has " .. slots .. " slots")
    for i, e in cars do
        local c = e.car
        c:repair()
        c:grid(i)
        c.held = not o.rolling
        if e ~= own or o.watch then
            local better = level + (#cars / 2 - i) * 0.012 + rand(-0.02, 0.02)
            c.driver = c.driver
                or { level = clamp(better, 0, 1.1), brave = rand(0.3, 0.8), mistakes = 0.15 * (1.1 - level) + 0.02 }
        end
    end
    R.player, R.state = own, "grid"
    go(function()
        wait(o.grid or 1.5)
        R.state = "countdown"
        local n = o.countdown or 3
        -- Fünf Lichter gehen an, dann alle aus. Wie lange sie stehen, weiß niemand vorher
        for i = 1, 5 do
            R.lights = i
            audio:play("synth:wood", { vol = 0.35, values = { 0.4, 1.8, 0.1, 0 } })
            wait(n / 5)
        end
        wait(rand(0.3, 1.4))
        R.lights = 0
        for _, e in cars do
            if e.alive then e.car.held = false end
        end
        R.state, R.clock = "racing", 0
        audio:play("synth:metal", { vol = 0.4, values = { 0.6, 1.7, 0.2, 0 } })
        if o.on_start then o.on_start() end
    end)
end

on("lap", function(e)
    if R.state ~= "racing" or not table.find(cars, e.who) or done[e.who] then return end
    local c = e.who.car
    -- Wer nach dem Sieger ins Ziel kommt, ist fertig, egal in welcher Runde
    local first = next(done) ~= nil
    if e.lap >= R.laps or first then
        done[e.who] = { time = R.clock + (R.laps - e.lap) * 1e4, clock = R.clock, laps = e.lap, best = c.best }
        if c.driver then
            local d = c.driver
            d.pace = 28
            c.driver = d
        end
        if e.who == R.player then
            R.state = "finished"
            if R.options.on_finish then go(function() R.options.on_finish(R.results()) end) end
        end
    end
end)
on_tick(function(dt)
    if R.state == "racing" or R.state == "finished" then R.clock += dt end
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
    require("skald/race/hud").draw(R, o)
end

-- Meisterschaft: mehrere Rennen, Punkte bleiben in `store`
function R.cup(o)
    local name = "cup/" .. (o.name or "cup")
    local c = { rounds = o.rounds, points = o.points or points }
    local function read() return store[name] or { round = 1, table = {} } end
    function c.round() return read().round end
    function c.done() return read().round > #c.rounds end
    function c.reset() store[name] = nil end
    -- Ergebnis eines Rennens eintragen. Fahrer heißen wie ihr Ding
    function c.add(results)
        local s = read()
        for i, r in results do
            local who = r.car.name
            s.table[who] = (s.table[who] or 0) + (c.points[i] or 0)
        end
        s.round += 1
        store[name] = s
        return c.standings()
    end
    function c.standings()
        local list = {}
        for who, n in read().table do
            table.insert(list, { name = who, points = n })
        end
        table.sort(list, function(a, b) return a.points > b.points or (a.points == b.points and a.name < b.name) end)
        return list
    end
    -- Die nächste Runde: `rounds` enthält Szenen
    function c.next()
        if not c.done() then change_scene(c.rounds[read().round]) end
    end
    return c
end
return R
