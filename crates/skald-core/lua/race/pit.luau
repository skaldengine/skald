-- Boxenstopps: Wer mit abgefahrenen oder falschen Reifen, leerem Tank oder einem Platten fährt, holt sich neue. Fahrer
-- des Computers entscheiden selbst, Menschen fahren in die Gasse und halten dort an, wo sie wollen.
local P = { rules = nil }
local OPTIONS = { change = 2.6, flow = 12, mend = 9, rain = "rain", must = 0, worn = 0.7 }
-- Je Auto: Stand, eigene Reifen für trockene Straße, Halte bis jetzt und woran die Mannschaft gerade arbeitet
local all = {}
-- Dieselben der Reihe nach: Über ein Netz muss jeder Rechner sie gleich durchgehen
local list = {}
local track = nil

-- Was die Mannschaft am vorigen Rennen geändert hat, das vielleicht noch läuft
local function clear()
    for _, e in list do
        local s = all[e]
        if not e.alive then continue end
        if s.human then e.car.limiter = nil end
        if s.fitted and s.fitted == e.car.tyres[1] then e.car:fit({ front = s.first[1], rear = s.first[2] }) end
    end
    all, list, P.rules = {}, {}, nil
end
function P.start(cars, o)
    clear()
    if not o then return end
    track = world:track()
    assert(track.pit, "race.start: pits needs a [pit] in the file of the track, see racing.md")
    P.rules = table.clone(OPTIONS)
    for k, v in if type(o) == "table" then o else {} do
        if OPTIONS[k] == nil then error(`race.start: pits has no option '{k}', see racing.md`, 3) end
        P.rules[k] = v
    end
    for i, e in cars do
        local c = e.car
        local dry = if c.tyres[1] == P.rules.rain then c.make_tyres[1] else c.tyres[1]
        local s = { stand = i, dry = dry, stops = 0, wait = i * 0.13, full = c.fuel, at = c.total }
        s.first = c.tyres
        s.plan = rand(0.35, 0.65)
        all[e] = s
        table.insert(list, e)
    end
end

local function wetness(c)
    local sum = 0
    for _, w in c.wheels do sum += w.wet end
    return sum / 4
end
-- Diese Reifen passen zum Wetter. Dazwischen bleibt jeder bei denen, die er hat
local function right_tyres(c, s)
    local wet, now = wetness(c), c.tyres[1]
    if wet > 0.45 then return P.rules.rain end
    if wet < 0.15 then return s.dry end
    return now
end
-- Benzin je Meter, seit zuletzt getankt wurde
local function thirst(c, s)
    local way = c.total - s.at
    return if way > 400 then math.max(s.full - c.fuel, 0) / way else 0
end
-- Warum es Zeit für einen Halt ist, oder nil. `left`: Runden mit dieser
local function reason(c, s, left)
    local worn, flat = 0, 0
    for _, w in c.wheels do worn, flat = math.max(worn, w.wear), math.max(flat, w.flat) end
    if flat > 0.3 then return "flat" end
    if left <= 1 then return nil end
    if c.tank > 0 and c.fuel < thirst(c, s) * track.length * 1.3 then return "fuel" end
    if worn > P.rules.worn then return "tyres" end
    if left > 2 and right_tyres(c, s) ~= c.tyres[1] then return "weather" end
    if c.damage > 0.6 then return "damage" end
    return nil
end

-- Was beim nächsten Halt geschieht. Ein Spiel darf es für einen Menschen ändern: race.pit.order(e).fuel = 40
function P.order(e)
    local s = all[e]
    if not s then return nil end
    s.order = s.order or {}
    return s.order
end
local function begin(c, s, left)
    local o = s.order or {}
    local new = if o.tyres == nil then right_tyres(c, s) else o.tyres
    local need = thirst(c, s) * track.length * (left + 0.4)
    if need <= 0 or left > 90 then need = c.tank end
    local fuel = clamp(math.max(o.fuel or need, c.fuel), 0, c.tank)
    local mend = if o.mend == nil then c.damage > 0.08 else o.mend
    local r = P.rules
    local time = math.max(if new then r.change else 0, (fuel - c.fuel) / r.flow, 0.5)
    if mend then time += 1.5 + c.damage * r.mend end
    s.work = { left = time, time = time, tyres = new, from = c.fuel, fuel = fuel, mend = mend }
end
-- true: fertig
local function serve(e, s, dt, left)
    local c = e.car
    if not s.work then begin(c, s, left) end
    local w = s.work
    w.left -= dt
    c.fuel = lerp(w.from, w.fuel, clamp(1 - w.left / w.time, 0, 1))
    if w.left > 0 then return false end
    if w.mend then c:repair() end
    if w.tyres then
        c:fit(w.tyres)
        s.fitted = c.tyres[1]
    end
    c.fuel = w.fuel
    s.work, s.order, s.full, s.at, s.stops = nil, nil, w.fuel, c.total, s.stops + 1
    emit("pit_stop", { who = e, time = w.time, tyres = c.tyres[1], stops = s.stops })
    return true
end

-- Ein Bild weiter. `laps`: so viele hat das Rennen, `racing`: Danach fährt niemand mehr hinein
function P.step(dt, laps, racing)
    if not P.rules then return end
    for _, e in list do
        if not e.alive then continue end
        local s, c = all[e], e.car
        local left = laps - math.max(c.lap, 1) + 1
        if c.driver then
            if s.human then
                -- Der Computer übernimmt: Er braucht keinen Begrenzer und fährt gleich weiter
                c.limiter, s.human, s.work = nil, nil, nil
                if racing then c.held = false end
            end
            local now = c.stopping
            if now == "there" then
                if serve(e, s, dt, left) then c:leave_pit() end
            elseif not now and racing then
                s.wait -= dt
                if s.wait <= 0 then
                    s.wait = 1
                    s.why = reason(c, s, left)
                    local due = s.stops < P.rules.must and c.lap >= laps * s.plan and left > 1
                    if s.why or due then c:pit(s.stand) end
                end
            end
        else
            local inside = c.in_pit
            s.human = true
            c.limiter = if inside then track.pit.speed else nil
            if not inside then
                s.served = false
                s.wait -= dt
                if s.wait <= 0 then s.wait, s.why = 0.5, reason(c, s, left) end
            elseif not s.served and (s.work or math.abs(c.speed) < 0.5) then
                -- Bis die Mannschaft fertig ist, steht der Wagen auf den Hebern
                c.held = true
                if serve(e, s, dt, left) then c.held, s.served, s.why = false, true, nil end
            end
        end
    end
end
-- Für Anzeigen: { why, left, inside, stops }
function P.see(e)
    local s = P.rules and all[e]
    if not s then return nil end
    return { why = s.why, left = s.work and s.work.left, inside = e.car.in_pit, stops = s.stops }
end

-- Ein harter Schlag neben einem Rad schlitzt den Reifen auf
on("crash", function(e)
    if not (P.rules and all[e.who] and e.who.alive) or e.speed < 9 then return end
    for i, w in e.who.car.wheels do
        if vector.magnitude(w.pos - e.pos) < 0.9 then e.who.car:puncture(i, 4) end
    end
end)
return P
