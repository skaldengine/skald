-- Geister: die beste Runde als Reihe von Orten. Kein zweites Auto rechnet mit, es fährt nur ein Bild davon.
local G = { step = 0.05 }
local taking, kept = {}, {}
local shown = nil

local function key(name)
    return "ghost/" .. name
end
-- `store` baut seine Tabellen bei jedem Lesen neu, also nur einmal lesen
local function best(name)
    if kept[name] == nil then kept[name] = store[key(name)] or false end
    return kept[name]
end
-- Jede Runde mitschreiben, nur für Autos, die jemand beobachtet
local function note(car, name)
    local t = taking[name]
    local lap = car.lap
    if not t or t.lap ~= lap then
        t = { lap = lap, list = {}, next = 0 }
        taking[name] = t
    end
    local now = car.lap_time
    if lap > 0 and now >= t.next then
        local p, q = car.pos, car.turn
        table.insert(t.list, { p.x, p.y, p.z, q[1], q[2], q[3], q[4] })
        t.next = #t.list * G.step
    end
end
-- Die beste Runde dieses Autos unter `name` behalten
function G.save(name, who)
    name = name or "best"
    on_tick(function()
        local e = who or world:find("player")
        if e and e.alive and e.car then note(e.car, name) end
    end)
    on("lap", function(e)
        local own = who or world:find("player")
        if e.who ~= own then return end
        local t = taking[name]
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
        g.dissolve = 0.45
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
function G.time(name)
    local r = best(name or "best")
    return r and r.time
end
return G
