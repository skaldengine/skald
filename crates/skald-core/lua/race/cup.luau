-- Meisterschaft: mehrere Rennen, Punkte bleiben in `store`.
local points = { 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 }

return function(o)
    if not o or type(o.rounds) ~= "table" then
        error("race.cup needs rounds, a list of scenes: race.cup{ rounds = { \"ring\", \"pass\" } }", 3)
    end
    local name = "cup/" .. (o.name or "cup")
    local c = { rounds = o.rounds, points = o.points or points }
    local function read() return store[name] or { round = 1, table = {} } end
    function c.round() return read().round end
    function c.done() return read().round > #c.rounds end
    function c.reset() store[name] = nil end
    -- Ergebnis eines Rennens eintragen. Fahrer heißen wie ihr Ding
    function c.add(results)
        local s = read()
        for i, r in results do
            -- Wen ein Skript nach dem Rennen entfernt hat, der hat keinen Namen mehr
            if not r.car.alive then continue end
            local who = r.car.name
            s.table[who] = (s.table[who] or 0) + (c.points[i] or 0)
        end
        s.round += 1
        store[name] = s
        return c.standings()
    end
    function c.standings()
        local list = {}
        for who, n in read().table do
            table.insert(list, { name = who, points = n })
        end
        table.sort(list, function(a, b) return a.points > b.points or (a.points == b.points and a.name < b.name) end)
        return list
    end
    -- Die nächste Runde: `rounds` enthält Szenen
    function c.next()
        if not c.done() then change_scene(c.rounds[read().round]) end
    end
    return c
end
