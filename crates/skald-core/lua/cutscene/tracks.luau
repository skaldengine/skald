-- Spuren einer Zwischenszene: Schlüssel auf der Zeitachse für Figuren, Licht, Klang, Stimmung, Zeit, Teilchen …
-- Zahlen laufen von Schlüssel zu Schlüssel, alles andere geschieht einmal, wenn seine Zeit kommt.
local actor = require("skald/cutscene/actor")
local ease = require("skald/cutscene/ease")
local lens = require("skald/cutscene/lens")
local shots = require("skald/cutscene/shots")
local T = {}
local thing, OWN = shots.thing, { t = true, ease = true }

-- Zahlen eines Dings oder der Umgebung: get(name) liest, set(name, wert) schreibt
local function numbers(tr, get, set)
    local names, before = ease.names(tr.key, OWN), {}
    for n in names do
        before[n] = get(n)
    end
    local all = function(from)
        for n in names do
            local v = from(n)
            if v ~= nil then set(n, v) end
        end
    end
    return {
        step = function(t) all(function(n) return ease.value(tr.key, n, t, before[n]) end) end,
        undo = function() all(function(n) return before[n] end) end,
    }
end
-- Jede Art: start(tr, name, say) gibt { step = f(t, snap), hit = f(key, age), lasting = f(key), finish, undo, over }.
-- age: So lange ist der Schlüssel beim Vorspulen schon vorbei. lasting: Er gilt auch, wenn man ihn überspringt
local kinds = {}
kinds.actor = actor.start
function kinds.light(tr)
    local e = thing(tr.who)
    local lamp = e:light() or {}
    local r = numbers(tr, function(n)
        if n == "power" or n == "glow" then return e[n] end
        -- Ohne eigene Farbe ist eine Lampe weiß. Was fehlt, kommt aus Rust als NULL, und das ist in Luau wahr
        if n == "color" and type(lamp[n]) ~= "table" then return { 1, 1, 1 } end
        return lamp[n]
    end, function(n, v)
        if not e.alive then return end
        if n == "power" or n == "glow" then e[n] = v else e:light({ [n] = v }) end
    end)
    return r
end
-- Aussehen eines Dings: snow, wet, dirt, dissolve, tint, fire …
function kinds.looks(tr)
    local e = thing(tr.who)
    return numbers(tr, function(n)
        local v = e[n]
        return if type(v) == "vector" then { v.x, v.y, v.z } else v
    end, function(n, v)
        if not e.alive then return end
        e[n] = if n == "fire_tint" or n == "dirt_color" then v3(v[1], v[2], v[3]) else v
    end)
end
function kinds.env(tr)
    return numbers(tr, function(n) return world.env[n] end, function(n, v) world.env[n] = v end)
end
function kinds.time(tr)
    local before = time.scale
    return {
        step = function(t) time.scale = ease.value(tr.key, "scale", t, before) or before end,
        finish = function() time.scale = before end,
    }
end
function kinds.fade(tr)
    local before = world.fade
    return {
        step = function(t) world.fade = ease.value(tr.key, "value", t, before) or before end,
        undo = function() world.fade = before end,
    }
end
kinds.camera = lens.start
local loops = 0
function kinds.sound()
    local on = {}
    return {
        hit = function(k, age)
            local e = if type(k.at) == "string" then thing(k.at) else nil
            local at = if k.at and not e then v3(k.at[1], k.at[2], k.at[3]) else nil
            if k.stop or on[k.name] or k.loop then
                -- Läuft weiter, bis ein Schlüssel ihn beendet oder die Szene aus ist. Dazwischen ändert sich nur `vol`
                local l = on[k.name]
                if not l then
                    loops += 1
                    l = { key = "cutscene" .. loops }
                    on[k.name] = l
                end
                l.vol = if k.stop then 0 else k.vol or l.vol or 1
                l.pitch = k.pitch or l.pitch
                l.on, l.pos = e or l.on, at or l.pos
                audio:loop(l.key, k.name, l.vol, k.fade or 0.6, { on = l.on, pos = l.pos, pitch = l.pitch })
                if k.stop then on[k.name] = nil end
            elseif not age then
                audio:play(k.name, { vol = k.vol, pitch = k.pitch, pos = if e then e.pos else at })
            end
        end,
        lasting = function(k) return k.stop end,
        finish = function()
            for n, l in on do
                audio:loop(l.key, n, 0, 0.8)
            end
            on = {}
        end,
    }
end
function kinds.music()
    return {
        hit = function(k) play_music(if k.name == "" then nil else k.name, k.vol, k.fade) end,
        lasting = function() return true end,
    }
end
function kinds.fx()
    local on = {}
    return {
        step = function(t)
            for i = #on, 1, -1 do
                if on[i].stop and t >= on[i].stop then
                    fx:stop(on[i].id)
                    table.remove(on, i)
                end
            end
        end,
        hit = function(k, age)
            local off = k.offset or { 0, 0, 0 }
            off = v3(off[1], off[2], off[3])
            local e = if k.at then thing(k.at) else nil
            local pos = if e then e.pos else v3(k.pos[1], k.pos[2], k.pos[3])
            if k.effect then
                -- Aus effects/: brennt, bis `secs` um sind, sonst bis zum Ende der Szene
                if age and age > (k.secs or math.huge) then return end
                local id = fx:play(k.effect, { pos = if e then off else pos + off, follow = e })
                table.insert(on, { id = id, stop = if k.secs then k.t + k.secs else nil })
            elseif not age then
                fx:burst({
                    kind = k.name, pos = pos + off, count = k.count or 20, vel = UP * (k.up or 1), spread = k.spread,
                    size = k.size,
                })
            end
        end,
        finish = function()
            for _, o in on do
                fx:stop(o.id)
            end
            on = {}
        end,
    }
end
function kinds.event()
    return { hit = function(k) emit(k.name, k) end, lasting = function() return true end }
end
function kinds.line(_, name, say)
    return {
        hit = function(k, age)
            if not age then go(function() say(name, k) end) end
        end,
    }
end
-- Listen an einer Einstellung: Jeder Eintrag nennt selbst, wen er meint
function kinds.face()
    return {
        hit = function(k, age)
            local e = thing(k.who)
            if not e.alive then return end
            local fade = if age then 0 else k.fade
            if k.express == "" then
                e:express(nil, fade)
            elseif k.express then
                e:express(k.express, k.strength, fade)
            end
            if k.set then e:face(k.set) end
            if k.say and not age then e:say(k.say, { text = k.text }) end
        end,
        lasting = function(k) return k.express == "" or k.set end,
    }
end
function kinds.anim()
    return {
        hit = function(k, age)
            local e = thing(k.who)
            if k.look then e:look(thing(k.look)) end
            local start = if age then age * (k.speed or 1) else nil
            if k.clip then e:play(k.clip, { fade = k.fade or 0.3, hold = k.hold, speed = k.speed, start = start }) end
        end,
    }
end

-- Sekunden bis zum letzten Schlüssel, auch in den Dateien, die eine Liste von Spuren nennt
local function long(list, deep)
    if deep > 8 then error("cutscenes call each other in circles", 0) end
    local ends = 0
    for _, tr in list or {} do
        for _, k in tr.key do
            local own = if tr.kind == "scene" then long(data("cutscenes/" .. k.name).track, deep + 1) else k.secs or 0
            ends = math.max(ends, k.t + own)
        end
    end
    return ends
end
-- Die Spuren einer anderen Datei, zum Beispiel eine Menge im Hintergrund, die mehrere Szenen brauchen
function kinds.scene(_tr, _name, say)
    local on = {}
    local all = function(f)
        return function(...)
            for _, j in on do
                if j[f] then j[f](...) end
            end
        end
    end
    return {
        step = function(t)
            for _, j in on do
                j.tick(t - j.at)
            end
        end,
        hit = function(k, age)
            for _, other in data("cutscenes/" .. k.name).track or {} do
                -- Spuren an einer Einstellung gehören zu deren Kamera
                if other.shot then continue end
                local j = T.start(other, k.name, say, age or 0)
                j.at = k.t
                table.insert(on, j)
                j.tick(age or 0)
            end
        end,
        lasting = function() return true end,
        over = function(p)
            for _, j in on do
                if j.over then p = j.over(p) end
            end
            return p
        end,
        finish = all("finish"),
        undo = all("undo"),
    }
end

-- Läuft los. Das Ergebnis: tick(t) in jedem Bild, finish(skipped) am Ende, undo() stellt alles wieder her.
-- from: Alles davor ist schon geschehen, dorthin wird vorgespult
function T.start(tr, name, say, from)
    local make = kinds[tr.kind]
    if not make then error("unknown track '" .. tr.kind .. "'", 0) end
    local r, at, last = make(tr, name, say), 1, 0
    local job = { ends = long({ tr }, 0), over = r.over, undo = r.undo }
    function job.tick(t)
        if r.step then r.step(t, last < from and t >= from) end
        last = t
        while tr.key[at] and tr.key[at].t <= t do
            local k = tr.key[at]
            at += 1
            if r.hit then r.hit(k, if k.t < from - 0.001 then from - k.t else nil) end
        end
    end
    function job.finish(skipped)
        -- Übersprungen: Was danach noch gelten soll, trotzdem herstellen
        if skipped then
            if r.step and #tr.key > 0 then r.step(tr.key[#tr.key].t, true) end
            for i = at, #tr.key do
                if r.hit and r.lasting and r.lasting(tr.key[i]) then r.hit(tr.key[i], 99) end
            end
        end
        if r.finish then r.finish(skipped) end
        if tr.restore and r.undo then r.undo() end
    end
    return job
end

return T
