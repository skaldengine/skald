-- Köpfe in einem Spielstand: Stimmung, was sie über andere wissen, ihr Leben und einfache Werte aus `me.data`. Beim
-- Laden baut das Skript sie wie immer auf, danach knüpft jeder dort an, wo er war. Dasselbe gilt, wenn seine Zone geht
-- und wiederkommt.
local mind = require("skald/ai/mind")
local spots = require("skald/ai/spots")
local memory = require("skald/ai/memory")
local remote = require("skald/ai/remote")
local who = require("skald/who")
local past = nil
-- Wer mit seiner Zone ging, und bis wann gerade welche gehen
local away, leaving = {}, -1

local function plain(t)
    local out = {}
    for k, v in t do
        local kind = type(v)
        if type(k) == "string" and (kind == "number" or kind == "string" or kind == "boolean") then out[k] = v end
    end
    return out
end

-- Einmal nachsehen, ob es etwas zu erinnern gibt
local function saved()
    if past ~= nil then return past end
    local m = world.restored and store._minds
    past = if m and m.scene == world.scene then m else false
    if past and past.hour then
        spots.set(past.hour, past.date)
        memory.count = past.deeds or 0
    end
    store._minds = nil
    return past
end

local function state(me, knows)
    return {
        level = me.level,
        mood = me:mood(),
        knows = knows,
        data = plain(me.data),
        hp = if me.f then me.f.hp else nil,
        gone = me.gone,
        hidden = me.hidden,
        memory = if me.memory and #me.memory > 0 then me.memory else nil,
        -- Der Platz, den er gerade hat oder zu dem er geht
        at = remote.state(me),
    }
end
on("zone", function(ev)
    if not ev.here then leaving = time.now + 3 end
end)
table.insert(mind.left, function(me)
    if not me.key or me.e.alive or time.now > leaving then return end
    -- Bis er wiederkommt, hat er vergessen, wen er suchte. Tot bleibt er
    local s = state(me, {})
    s.level, s.mood, s.at = "calm", 0, nil
    away[me.key] = s
end)

on("saving", function()
    local all = {}
    for _, me in mind.list do
        local key = me.e.key
        if not key then continue end
        -- Gleich nach dem Laden gespeichert: Was er noch nicht aufgenommen hat, kommt unten dazu
        if not me.woken then continue end
        local knows = {}
        for _, k in me.e:known() do
            local name = k.who.alive and k.who.key
            if name then
                local p = k.pos
                table.insert(knows, { who = name, aware = k.aware, pos = { p.x, p.y, p.z }, ago = k.since })
            end
        end
        all[key] = state(me, knows)
    end
    local p = saved()
    for _, list in { away, p and p.all or {} } do
        for key, s in list do
            all[key] = all[key] or s
        end
    end
    if next(all) == nil then return end
    store._minds = {
        scene = world.scene, hour = spots.hour, date = spots.date, deeds = memory.count, all = all,
    }
end)
-- Nur für die Datei, nicht für die laufende Szene. Was noch niemand abgeholt hat, wartet in `past`
on("saved", function() store._minds = nil end)

local function named(key)
    for _, m in mind.list do
        if m.e.alive and m.e.key == key then return m.e end
    end
    for _, p in who.all() do
        if p.e.key == key then return p.e end
    end
    return world:find(key)
end

table.insert(mind.begun, function(me)
    local p, key = saved(), me.key
    local s = key and (away[key] or p and p.all[key])
    if not s then
        remote.start(me, false)
        return
    end
    -- Seine Zone war fort, und die Zeit ging weiter
    local passed = away[key] ~= nil
    away[key] = nil
    if p then p.all[key] = nil end
    for k, v in s.data or {} do
        me.data[k] = v
    end
    me.memory = s.memory
    if s.hidden then me.e.visible = true end
    if me.f and s.hp then
        me.f.hp, me.f.shown = s.hp, s.hp
    end
    if s.gone then
        -- Dass er fiel, wissen die anderen schon
        me.gone, me.missed = true, true
        if me.f then
            me.f.hp, me.f.state, me.f.free = 0, "tot", false
        end
        -- Er lag schon da. Das Spiel legt ihn hin, ohne es noch einmal zu zählen
        emit("ai:fallen", { me = me, who = me.e })
        return
    end
    for _, k in s.knows or {} do
        local e = named(k.who)
        if e then me.e:tell(e, v3(k.pos[1], k.pos[2], k.pos[3]), k.aware, k.ago) end
    end
    me:set_level(s.level, "remembers")
    me.since = time.now - s.mood
    if s.at then remote.restore(me, s.at) end
    remote.start(me, not passed)
end)
