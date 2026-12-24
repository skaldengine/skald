-- Tageslauf: Was ist jetzt dran? Eine Zeile ist { 6, "work" }, { 22, "sleep", "bed_3" } oder ausführlich
--   { hour = 19, kind = "talk", place = "tavern", days = { 6, 7 }, weather = "fine", chance = 0.5 }
-- Es gilt die letzte, deren Stunde schon war und die heute passt.
local clock = require("skald/ai/spots/clock")
local P = require("skald/parts")
local L = {}

local KEYS = {
    hour = P.need("number"), kind = P.need("string"), place = P.may("string"), days = P.may("list"),
    weather = P.may("string"), chance = P.may("number"),
}
local HOW = '[[6, "work"], [19, "sit"]], with a name for a place of its own: [22, "sleep", "bed_3"]'

-- Prüfen, wie es in einer Datei steht
function L.check(list, where)
    local always = false
    for k, p in list do
        if type(p) == "table" and #p == 0 and next(p) ~= nil then
            local o = P.options({ keys = KEYS }, p, `{where}[{k}]`)
            if o.weather and o.weather ~= "rain" and o.weather ~= "fine" then
                error(`{where}[{k}]: weather has to be "rain" or "fine", not "{o.weather}"`, 0)
            end
            for _, d in o.days or {} do
                if type(d) ~= "number" or d < 1 then error(`{where}[{k}]: days are numbers, 1 is the first`, 0) end
            end
            always = always or not (o.weather or o.days or o.chance)
            continue
        end
        always = true
        local fits = type(p) == "table" and type(p[1]) == "number" and type(p[2]) == "string"
        if not fits or p[3] ~= nil and type(p[3]) ~= "string" then
            error(`{where} has to be a list of hours and kinds of spots: {HOW}`, 0)
        end
    end
    if #list == 0 then error(`{where} is empty`, 0) end
    if not always then
        error(`{where} needs one entry without days, weather and chance, for when none of the others fits`, 0)
    end
end

-- Zahl aus seinem Namen: Beim nächsten Laden ist es dieselbe
local function seed(me)
    if not me.seed then
        local s, n = me.e.key or me.e.name, 7
        if s == "" then n = me.e.id end
        for k = 1, #s do
            n = (n * 31 + string.byte(s, k)) % 65521
        end
        me.seed = n
    end
    return me.seed
end
-- Gewürfelt für diesen Tag und diese Zeile: den ganzen Tag dasselbe
local function luck(me, date, k)
    local x = math.sin(seed(me) * 12.9898 + date * 78.233 + k * 37.719) * 43758.5453
    return x - math.floor(x)
end

local function fits(p, k, me, date)
    if p.days and not table.find(p.days, clock.weekday(date)) then return false end
    if p.weather and (p.weather == "rain") ~= (clock.weather() > 0) then return false end
    return not p.chance or me == nil or luck(me, date, k) < p.chance
end

-- Welche Art von Ort gilt jetzt, welcher Ort gehört ihm allein, seit wie vielen Stunden gilt das? who: ein Kopf, oder
-- wie viele Stunden später es für ihn anfängt
function L.now(plan, who)
    local me = if type(who) == "table" then who else nil
    local hour, date = clock.hour - (if me then me.late or 0 else who or 0), clock.date
    if hour < 0 then
        hour, date = hour + 24, date - 1
    elseif hour >= 24 then
        hour, date = hour - 24, date + 1
    end
    local best, from
    for k, p in plan do
        local h = p.hour or p[1]
        if h <= hour and fits(p, k, me, date) then
            best, from = p, h
        end
    end
    if not best then
        -- Noch gilt, was gestern zuletzt dran war
        for k, p in plan do
            if fits(p, k, me, date - 1) then
                best, from = p, (p.hour or p[1]) - 24
            end
        end
    end
    if not best then
        best, from = plan[1], hour
    end
    return best.kind or best[2], best.place or best[3], hour - from
end

return L
