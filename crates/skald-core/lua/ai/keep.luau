-- Köpfe in einem Spielstand: Stimmung, was sie über andere wissen, ihr Leben und einfache Werte aus `me.data`. Beim
-- Laden baut das Skript sie wie immer auf, danach knüpft jeder dort an, wo er war.
local mind = require("skald/ai/mind")
local spots = require("skald/ai/spots")
local who = require("skald/who")
local past = nil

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
    if past and past.hour then spots.hour = past.hour end
    store._minds = nil
    return past
end

on("saving", function()
    local all = {}
    for _, me in mind.list do
        local key = me.e.key
        if not key then continue end
        if not me.woken then
            -- Gleich nach dem Laden gespeichert: Was er noch nicht aufgenommen hat, bleibt stehen
            local p = saved()
            all[key] = p and p.all[key] or nil
            continue
        end
        local knows = {}
        for _, k in me.e:known() do
            local name = k.who.alive and k.who.key
            if name then
                local p = k.pos
                table.insert(knows, { who = name, aware = k.aware, pos = { p.x, p.y, p.z }, ago = k.since })
            end
        end
        all[key] = {
            level = me.level,
            mood = me:mood(),
            knows = knows,
            data = plain(me.data),
            hp = if me.f then me.f.hp else nil,
            gone = me.gone,
        }
    end
    if next(all) == nil then return end
    store._minds = { scene = world.scene, hour = spots.hour, all = all }
end)
-- Nur für die Datei, nicht für die laufende Szene. Was noch niemand abgeholt hat, wartet weiter
on("saved", function()
    if past ~= nil or not world.restored then store._minds = nil end
end)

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
    local p = saved()
    local key = p and me.e.key
    local s = key and p.all[key]
    if not s then return end
    p.all[key] = nil
    for k, v in s.data or {} do
        me.data[k] = v
    end
    if me.f and s.hp then
        me.f.hp, me.f.shown = s.hp, s.hp
    end
    if s.gone then
        me.gone = true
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
end)
