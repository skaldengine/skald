-- Spur einer Figur oder eines Dings: Weg, Drehung, Aufnahmen mit Überblendung, Blick, Gesicht, Hände.
local ease = require("skald/cutscene/ease")
local rigs = require("skald/cutscene/rigs")
local shots = require("skald/cutscene/shots")
local voice = require("skald/voice")
local A = {}
local HANDS = "cutscene" -- Name der Ebene, auf der Gesten liegen

local function vec(p) return v3(p[1], p[2], p[3]) end
-- Eine Stelle, ein Ding oder nichts mehr
local function goal(v)
    if v == "" then return nil end
    return if type(v) == "table" then vec(v) else shots.thing(v)
end

-- Weg über die Zeit: An jedem Schlüssel ist er zu dessen Zeit, dazwischen ohne Ruck im Tempo (monotone Kurve)
local function pace(keys, far)
    local n = #keys
    local slope, d = {}, {}
    for i = 1, n - 1 do
        d[i] = (far[i + 1] - far[i]) / math.max(keys[i + 1].t - keys[i].t, 1e-3)
    end
    slope[1], slope[n] = d[1], d[n - 1]
    for i = 2, n - 1 do
        slope[i] = if d[i - 1] * d[i] <= 0 then 0 else 2 / (1 / d[i - 1] + 1 / d[i])
    end
    return function(t)
        local i = 1
        while i < n - 1 and t >= keys[i + 1].t do
            i += 1
        end
        local h = math.max(keys[i + 1].t - keys[i].t, 1e-3)
        local k = clamp((t - keys[i].t) / h, 0, 1)
        local e = keys[i + 1].ease
        if e then return lerp(far[i], far[i + 1], ease.at(e, k)) end
        local q = 1 - k
        return far[i] * (1 + 2 * k) * q * q + slope[i] * h * k * q * q
            + far[i + 1] * (3 - 2 * k) * k * k - slope[i + 1] * h * k * k * q
    end
end
-- Abschnitte des Wegs. `jump = true` beginnt einen neuen: Dort steht sie sofort
local function ways(tr, e)
    local out, now = {}, nil
    for _, k in tr.key do
        if not k.pos then continue end
        if k.jump or not now then
            now = { keys = {}, jump = k.jump }
            table.insert(out, now)
        end
        table.insert(now.keys, k)
    end
    local first = out[1]
    -- Vom Platz in der Szene aus dorthin
    if first and not first.jump and first.keys[1].t > 0 then
        table.insert(first.keys, 1, { t = 0, pos = { e.pos.x, e.pos.y, e.pos.z } })
    end
    for _, w in out do
        w.from, w.to = w.keys[1].t, w.keys[#w.keys].t
        local pts = {}
        for _, k in w.keys do
            table.insert(pts, k.pos)
        end
        if #pts > 1 then
            local at, long, marks = rigs.path(pts)
            local far = pace(w.keys, marks)
            w.at = function(t) return at(far(t) / math.max(long, 1e-3)) end
        else
            w.at = function() return vec(pts[1]) end
        end
    end
    return out
end
local function on_way(list, t)
    local now = nil
    for _, w in list do
        if t >= w.from then now = w end
    end
    return now
end
local function has(tr, name)
    for _, k in tr.key do
        if k[name] ~= nil then return true end
    end
    return false
end

function A.start(tr)
    local e = shots.thing(tr.who)
    -- Figuren laufen, damit die Beine stimmen, alles andere wird gesetzt
    local walks = pcall(function() return e.vel end)
    local list, turns, tilts, sizes = ways(tr, e), has(tr, "yaw"), has(tr, "rot"), has(tr, "size")
    local was = {
        pos = e.pos, yaw = e.yaw, visible = e.visible, size = e.scale, base = e.base_clip,
        held = false, gesture = false, face = false, hung = false, hands = {},
    }
    local seen = nil -- der Abschnitt, in dem sie gerade ist
    local r = {}
    -- snap: hierher wurde vorgespult, also steht sie schon dort
    function r.step(t, snap)
        if not e.alive then return end
        local w, busy = on_way(list, t), false
        if w and (t <= w.to + 0.05 or seen ~= w or snap) then
            local want = w.at(t)
            local off = flat(want - e.pos)
            local far = vector.magnitude(off)
            if not walks then
                e.pos = want
            elseif snap or (seen ~= w and (w.jump or far > 1.5)) then
                -- Sie blickt, wohin sie zuletzt ging
                local d = flat(want - w.at(math.max(t - 0.3, w.from)))
                e:teleport(want, if vector.magnitude(d) > 0.02 then yaw_to(v3(), d) else nil)
            else
                -- Der Weg hält seine Zeiten auch in Zeitlupe ein, eine Geschwindigkeit zählt in Sekunden des Spiels
                local speed = math.min(far * 6, 7) / math.max(time.scale, 0.05)
                e.vel = if t >= w.to or far < 0.02 then v3() else off / far * speed
                busy = far > 0.05 and t < w.to
                if busy then turn(e, yaw_to(v3(), off), 400, time.real_dt) end
            end
            seen = w
        end
        if turns and not busy then
            local yaw = ease.angle(tr.key, "yaw", t)
            if yaw then
                if walks and not snap then turn(e, yaw, 400, time.real_dt) else e.yaw = yaw end
            end
        end
        if tilts then
            local v = ease.value(tr.key, "rot", t)
            if v then e:rotate(v[1], v[2], v[3]) end
        end
        if sizes then e.scale = ease.value(tr.key, "size", t, was.size) or e.scale end
    end
    -- age: So lange ist der Schlüssel schon vorbei, weil vorgespult wurde. nil: Er kommt gerade
    function r.hit(k, age)
        if not e.alive then return end
        local fade = if age then 0 else k.fade
        if k.clip == "" then
            e:stop(fade)
        elseif k.clip then
            local start = (k.start or 0) + (age or 0) * (k.speed or 1)
            e:play(k.clip, { fade = fade or 0.3, hold = k.hold, speed = k.speed, start = start })
            was.held = true
        end
        if k.base then e:base(k.base) end
        if k.gesture then
            if k.gesture == "" then e:overlay(HANDS, nil, { fade = fade or 0.3 })
            elseif not age then e:overlay(HANDS, k.gesture, { fade = fade or 0.3, speed = k.speed }) end
            was.gesture = k.gesture ~= ""
        end
        if k.look then e:look(goal(k.look)) end
        for hand, to in k.reach or {} do
            e:reach(hand, goal(to), { fade = fade or 0.3 })
            was.hands[hand] = to ~= ""
        end
        if k.mood == "" then
            e:express(nil, fade)
        elseif k.mood then
            voice.express(e, k.mood, k.strength, fade)
            was.face = true
        end
        if k.face then e:face(k.face) end
        if k.say and not age then e:say(k.say, { text = k.text }) end
        if k.visible ~= nil then e.visible = k.visible end
        if k.on == "" then
            e:detach()
        elseif k.on then
            local name, bone = string.match(k.on, "^([^:]+):?(.*)$")
            local at = if k.offset then vec(k.offset) else nil
            local rot = if k.tilt then vec(k.tilt) else nil
            e:attach(shots.thing(name), if bone == "" then nil else bone, at, rot)
            was.hung = true
        end
    end
    -- Was der Rest der Spur nach dem Überspringen noch bewirkt
    function r.lasting(k)
        return k.base or k.look or k.visible ~= nil or k.hold or k.on or k.face or k.clip == "" or k.mood == ""
    end
    function r.finish()
        if e.alive and walks and seen then e.vel = v3() end
    end
    -- Alles wie vor der Szene
    function r.undo()
        if not e.alive then return end
        if was.hung then e:detach() end
        if walks then
            e:teleport(was.pos, was.yaw)
        else
            e.pos = was.pos
            if turns then e.yaw = was.yaw end
        end
        if sizes then e.scale = was.size end
        e.visible = was.visible
        if was.held then e:stop(0) end
        if was.base then e:base(was.base) end
        if was.gesture then e:overlay(HANDS, nil) end
        if was.face then pcall(function() e:express(nil, 0) end) end
        for hand, on in was.hands do
            if on then e:reach(hand, nil) end
        end
    end
    return r
end

return A
