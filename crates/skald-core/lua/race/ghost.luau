-- Geister: die beste Runde als Reihe von Orten. Kein zweites Auto rechnet mit, es fährt nur ein Bild davon.
local G = { step = 0.05 }
local kept = {}

local function key(name)
    return "ghost/" .. name
end
-- Was `ghost/` heißt, baut `store` bei jedem Lesen neu, also nur einmal lesen
local function best(name)
    if kept[name] == nil then kept[name] = store[key(name)] or false end
    return kept[name]
end
-- Jede Runde mitschreiben, nur für Autos, die jemand beobachtet. `t` ist die laufende Runde
local function note(car, t)
    local lap = car.lap
    if not t or t.lap ~= lap then
        t = { lap = lap, list = {}, next = 0 }
    end
    local now = car.lap_time
    if lap > 0 and now >= t.next then
        local p, q = car.pos, car.turn
        table.insert(t.list, { p.x, p.y, p.z, q[1], q[2], q[3], q[4] })
        t.next = #t.list * G.step
    end
    return t
end
-- Die beste Runde dieses Autos unter `name` behalten
function G.save(name, who)
    name = name or "best"
    -- Zwei Fahrer dürfen unter demselben Namen schreiben, jeder seine Runde
    local t = nil
    on_tick(function()
        local e = who or world:find("player")
        if e and e.alive and e.car then t = note(e.car, t) end
    end)
    on("lap", function(e)
        local own = who or world:find("player")
        if e.who ~= own then return end
        local old = best(name)
        if t and #t.list > 20 and (not old or e.time < old.time) then
            kept[name] = { time = e.time, step = G.step, list = t.list }
            store[key(name)] = kept[name]
        end
    end)
end
-- Ein Bild des Autos mit allem, was daran hängt, so wie es gerade steht
local function build(own)
    local function copy(e, name)
        local g = world:spawn({ model = e.model, name = name, rt = false })
        g.dissolve = -0.6
        return g
    end
    local body = copy(own, "ghost")
    body.pos = own.pos
    body:turn_to(table.unpack(own.car.turn))
    for i, e in own.car.things do
        local g = copy(e, "ghost " .. i)
        g:attach_like(body, e, own)
    end
    return body
end
-- Den gemerkten Geist neben diesem Auto fahren lassen. `models`: Karosserie und Räder kommen vom Auto selbst
function G.show(name, who)
    name = name or "best"
    local shown = nil
    on_tick(function()
        local own = who or world:find("player")
        local rec = best(name)
        if not (own and own.alive and own.car and rec) then return end
        if not shown or not shown.alive then
            shown = build(own)
        end
        local car = own.car
        local at = car.lap_time / rec.step
        local i = math.floor(at)
        local a, b = rec.list[i + 1], rec.list[i + 2]
        shown.visible = car.lap > 0 and b ~= nil
        if not b then return end
        local k = at - i
        shown.pos = v3(lerp(a[1], b[1], k), lerp(a[2], b[2], k), lerp(a[3], b[3], k))
        shown:turn_to(lerp(a[4], b[4], k), lerp(a[5], b[5], k), lerp(a[6], b[6], k), lerp(a[7], b[7], k))
    end)
end
-- Wie viele Sekunden dieses Auto gerade hinter der besten Runde liegt, unter 0: davor. nil, solange es keine gibt
local ahead = {}
function G.delta(name, who)
    local e, rec = who or world:find("player"), best(name or "best")
    if not (rec and e and e.alive and e.car) or e.car.lap < 1 then return nil end
    local list, car = rec.list, e.car
    local a = ahead[e]
    if not a or a.lap ~= car.lap or a.list ~= list then
        a = { lap = car.lap, list = list, i = 1 }
        ahead[e] = a
    end
    local p = car.pos
    local function off(i)
        local q = list[i]
        return if q then (q[1] - p.x) ^ 2 + (q[2] - p.y) ^ 2 + (q[3] - p.z) ^ 2 else math.huge
    end
    -- Vorwärts zur nächsten Stelle. Ein paar Plätze weit, damit eine Kehre nebenan nichts überspringt
    for _ = 1, 40 do
        local next = nil
        for k = 1, 6 do
            if off(a.i + k) < off(a.i) then next = a.i + k end
        end
        if not next then break end
        a.i = next
    end
    -- Nach einem Ausritt: einmal in der Sekunde nachsehen, wo die alte Spur wieder am nächsten ist
    if off(a.i) > 900 and time.now > (a.look or 0) then
        a.look = time.now + 1
        for i = a.i + 1, #list do
            if off(i) < off(a.i) then a.i = i end
        end
    end
    local q, r = list[a.i], list[a.i + 1]
    local part = 0
    if q and r then
        local way = v3(r[1] - q[1], r[2] - q[2], r[3] - q[3])
        local long = vector.dot(way, way)
        if long > 1e-4 then part = clamp(vector.dot(p - v3(q[1], q[2], q[3]), way) / long, -1, 1) end
    end
    -- Weit neben der alten Spur sagt der Vergleich nichts
    if off(a.i) > 900 then return nil end
    return car.lap_time - (a.i - 1 + part) * rec.step
end
function G.time(name)
    local r = best(name or "best")
    return r and r.time
end
return G
