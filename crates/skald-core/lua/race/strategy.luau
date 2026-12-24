-- Strategie: wie weit Benzin und Reifen noch reichen, wie viele Halte bis zum Ende nötig sind, und was beim nächsten
-- geschieht. Gemessen wird Runde für Runde an dem, was das Auto wirklich verbraucht.
--   local plan = race.strategy.see(player)     -- plan.fuel, plan.tyres: Runden, plan.stops, plan.within
--   race.strategy.menu(player)                 -- Reifen, Benzin und Reparatur für den nächsten Halt aussuchen
local pit = require("skald/race/pit")
local T = {}
local all = setmetatable({}, { __mode = "k" })

local function worn(c)
    local w = 0
    for _, x in c.wheels do w = math.max(w, x.wear) end
    return w
end
-- Verbrauch der laufenden Strecke, seit dem letzten Halt. Zwei Drittel zählen davor: Eine langsame Runde kippt nichts
local function measure(e)
    local c, s = e.car, all[e]
    local fuel, wear = c.fuel, worn(c)
    if not s or fuel > s.fuel + 0.01 or wear < s.wear - 0.01 or c.total < s.at then
        s = { at = c.total, fuel = fuel, wear = wear, burn = s and s.burn, rub = s and s.rub }
        all[e] = s
        return s
    end
    local way = (c.total - s.at) / world:track().length
    -- Eine viertel Runde, bevor eine Zahl etwas taugt
    if way > 0.25 then
        local burn, rub = (s.fuel - fuel) / way, (wear - s.wear) / way
        s.burn = if s.burn then lerp(burn, s.burn, 0.66) else burn
        s.rub = if s.rub then lerp(rub, s.rub, 0.66) else rub
        s.at, s.fuel, s.wear = c.total, fuel, wear
    end
    return s
end
-- { left, fuel, tyres, within, stops, need }: Runden bis zum Ziel, Reichweite in Runden (nil: reicht immer oder noch
-- unbekannt), in wie vielen Runden der nächste Halt sein muss, wie viele noch kommen, und Liter bis ins Ziel
function T.see(e)
    local race = require("skald/race")
    if race.state == "none" or not (e and e.alive) or not world:track() then return nil end
    local c, s = e.car, measure(e)
    local limit = if pit.rules then pit.rules.worn else 0.7
    local left = math.max(race.laps - math.max(c.total, 0) / world:track().length, 0)
    local out = { left = left, stops = 0 }
    if c.tank > 0 and s.burn and s.burn > 1e-4 then
        out.fuel = c.fuel / s.burn
        out.need = math.min(left * s.burn * 1.03, c.tank)
    end
    if s.rub and s.rub > 1e-4 then out.tyres = math.max(limit - worn(c), 0) / s.rub end
    local reach = math.min(out.fuel or math.huge, out.tyres or math.huge)
    if reach < left then
        out.within = reach
        -- So weit kommt ein voller Tank mit neuen Reifen
        local full = math.min(
            if out.fuel then c.tank / s.burn else math.huge,
            if out.tyres then limit / s.rub else math.huge
        )
        out.stops = math.ceil((left - reach) / math.max(full, 0.5))
    end
    return out
end

local function laps(n) return string.format("%.1f laps", n) end
-- o: { tyres = { "road", "rain" }, back = f }. Ohne `tyres`: die, mit denen es gebaut ist, und die für Regen
function T.menu(e, o)
    o = o or {}
    local menu = require("skald/menu")
    local order = pit.order(e)
    if not order then return false end
    local c = e.car
    local function pick(title, values, value, set)
        menu.pick({ title = title, values = values, value = value, back = o.back, pick = set })
    end
    local plan = T.see(e) or {}
    local function repair()
        local list = { { value = true, label = "Repair" }, { value = false, label = "Leave it as it is" } }
        pick("Damage", list, order.mend, function(v)
            order.mend = v
            if o.back then o.back() end
        end)
    end
    local function fuel()
        if c.tank <= 0 then return repair() end
        local to_end = if plan.need then `To the end   {string.format("%.0f l", plan.need)}` else "To the end"
        local list = { { value = -1, label = to_end }, { value = c.fuel, label = "Nothing" } }
        for k = 1, 4 do
            local n = c.tank * k / 4
            if n > c.fuel then table.insert(list, { value = n, label = string.format("Up to %.0f l", n) }) end
        end
        pick("Fuel", list, order.fuel or -1, function(v)
            order.fuel = if v < 0 then nil else v
            repair()
        end)
    end
    local names = o.tyres or { c.make_tyres[1], pit.rules.rain }
    local list = { { value = "auto", label = "Tyres for the weather" }, { value = "keep", label = "Keep these" } }
    for _, n in names do table.insert(list, { value = n, label = n }) end
    local now = if order.tyres == false then "keep" else order.tyres or "auto"
    pick("Tyres" .. (if plan.tyres then "   " .. laps(plan.tyres) else ""), list, now, function(v)
        order.tyres = if v == "keep" then false elseif v == "auto" then nil else v
        fuel()
    end)
    return true
end

-- Zwei Zeilen für die Anzeige: Reichweite, und was am Himmel kommt
function T.lines(e)
    local p, out = T.see(e), {}
    if not p then return out end
    if p.within and p.left > 1 then
        local what = if p.within == p.fuel then "Fuel" else "Tyres"
        table.insert(out, `{what} for {laps(p.within)}`)
    end
    local w = require("skald/race/sky").next()
    if w then
        table.insert(out, if w.laps < 0.1 then `{w.state} now` else `{w.state} in {laps(w.laps)}`)
    end
    return out
end
return T
