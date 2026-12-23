-- Spuren einer Zwischenszene: Schlüssel auf der Zeitachse für Figuren, Licht, Klang, Stimmung, Zeit, Teilchen …
-- Werte mit einem Anfang und Ende laufen weich dazwischen, alles andere geschieht einmal, wenn seine Zeit kommt.
local voice = require("skald/voice")
local rigs = require("skald/cutscene/rigs")
local T = {}

local function thing(name)
    return world:find(name) or error("the scene has no entity '" .. tostring(name) .. "'", 0)
end
local function mix(a, b, k)
    if type(a) == "number" then return a + (b - a) * k end
    if type(a) ~= "table" then return if k < 1 then a else b end
    local o = {}
    for i, v in a do
        o[i] = mix(v, b[i], k)
    end
    return o
end
-- Wert eines Namens zur Zeit t. Vor dem ersten Schlüssel gilt, was vorher war
local function value(tr, name, t, before)
    local a, b
    for _, k in tr.key do
        if k[name] ~= nil then
            if k.t <= t then
                a = k
            else
                b = k
                break
            end
        end
    end
    if not a and not b then return nil end
    if not a then
        if before == nil then return nil end
        a = { t = 0, [name] = before }
        -- Von dem, was war, zum ersten Schlüssel
        return mix(before, b[name], smooth(t / math.max(b.t, 1e-3)))
    end
    if not b then return a[name] end
    local k = (t - a.t) / (b.t - a.t)
    return mix(a[name], b[name], if b.ease == "linear" then k else smooth(k))
end
local function fields(tr, skip)
    local out = {}
    for _, k in tr.key do
        for n in k do
            if not skip[n] then out[n] = true end
        end
    end
    return out
end

local kinds = {}
-- Jede Art: start(tr) gibt { step = f(t), hit = f(key), last = was nach dem Überspringen gelten muss }
function kinds.actor(tr, name)
    local e = thing(tr.who)
    local moves = {}
    for _, k in tr.key do
        if k.pos then table.insert(moves, k) end
    end
    local path
    if #moves > 1 then
        local pts = {}
        for _, k in moves do
            table.insert(pts, k.pos)
        end
        path = rigs.path(pts)
    end
    return {
        step = function(t)
            if not path or not e.alive then return end
            local first, last = moves[1], moves[#moves]
            if t < first.t or t > last.t + 0.05 then return end
            local k = clamp((t - first.t) / (last.t - first.t), 0, 1)
            local want = path(k)
            -- Figuren laufen dorthin, damit die Beine stimmen, alles andere wird gesetzt
            local ok = pcall(function() return e.vel end)
            if ok then
                local d = flat(want - e.pos)
                local far = vector.magnitude(d)
                e.vel = if k >= 1 or far < 0.02 then v3() else d / far * math.min(far * 6, 7)
                if far > 0.05 then turn(e, yaw_to(v3(), d), 400, time.real_dt) end
            else
                e.pos = want
            end
        end,
        hit = function(k, skipped)
            if not e.alive then return end
            if k.clip then e:play(k.clip, { fade = k.fade or 0.3, hold = k.hold, speed = k.speed }) end
            if k.base then e:base(k.base) end
            if k.look then e:look(if k.look == "" then nil else thing(k.look)) end
            if k.mood then voice.express(e, k.mood, k.strength, k.fade) end
            if k.yaw and not k.pos then e.yaw = k.yaw end
            if k.visible ~= nil then e.visible = k.visible end
            if skipped and k.pos then e:teleport(v3(k.pos[1], k.pos[2], k.pos[3]), k.yaw) end
        end,
        lasting = function(k) return k.base or k.look or k.pos or k.visible ~= nil or k.hold end,
    }
end
function kinds.light(tr)
    local e = thing(tr.who)
    local names = fields(tr, { t = true, ease = true })
    local before = {}
    for n in names do
        before[n] = e[n]
    end
    return {
        step = function(t)
            if not e.alive then return end
            for n in names do
                local v = value(tr, n, t, before[n])
                if v ~= nil then e[n] = v end
            end
        end,
    }
end
function kinds.env(tr)
    local names = fields(tr, { t = true, ease = true })
    local before = {}
    for n in names do
        before[n] = world.env[n]
    end
    return {
        step = function(t)
            for n in names do
                local v = value(tr, n, t, before[n])
                if v ~= nil then world.env[n] = v end
            end
        end,
    }
end
function kinds.time(tr)
    return {
        step = function(t)
            local v = value(tr, "scale", t, 1)
            if v then time.scale = v end
        end,
        finish = function() time.scale = 1 end,
    }
end
function kinds.fade(tr)
    return {
        step = function(t)
            local v = value(tr, "value", t, world.fade)
            if v then world.fade = v end
        end,
    }
end
function kinds.sound()
    return {
        hit = function(k)
            local at = if k.at then thing(k.at).pos else nil
            audio:play(k.name, { vol = k.vol, pitch = k.pitch, pos = at })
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
    return {
        hit = function(k)
            local p = if k.at then thing(k.at).pos else v3(k.pos[1], k.pos[2], k.pos[3])
            local off = k.offset or { 0, 0, 0 }
            fx:burst({
                kind = k.name,
                pos = p + v3(off[1], off[2], off[3]),
                count = k.count or 20,
                vel = UP * (k.up or 1),
                spread = k.spread,
                size = k.size,
            })
        end,
    }
end
function kinds.event()
    return { hit = function(k) emit(k.name, k) end, lasting = function() return true end }
end
function kinds.line(tr, name, say)
    return {
        hit = function(k)
            go(function() say(k.who, k.text, k.secs, k.voice, k.id) end)
        end,
    }
end

-- Läuft los. Das Ergebnis: tick(t) in jedem Bild, finish(skipped) am Ende
function T.start(tr, name, say)
    local make = kinds[tr.kind]
    if not make then error("unknown track '" .. tr.kind .. "'", 0) end
    local r = make(tr, name, say)
    local at = 1
    return {
        tick = function(t)
            if r.step then r.step(t) end
            while tr.key[at] and tr.key[at].t <= t do
                if r.hit then r.hit(tr.key[at]) end
                at += 1
            end
        end,
        finish = function(skipped)
            -- Übersprungen: was danach noch gelten soll, trotzdem herstellen
            if skipped then
                if r.step and tr.kind ~= "actor" and #tr.key > 0 then r.step(tr.key[#tr.key].t) end
                for i = at, #tr.key do
                    if r.hit and r.lasting and r.lasting(tr.key[i]) then r.hit(tr.key[i], true) end
                end
            end
            if r.finish then r.finish() end
        end,
        ends = if #tr.key > 0 then tr.key[#tr.key].t else 0,
    }
end

return T
