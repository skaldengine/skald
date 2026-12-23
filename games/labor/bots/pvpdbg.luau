-- scene: pvp
-- time: 200
local shooter = require("skald/shooter")
local match = require("skald/match")
local n, last = {}, 0
for _, e in { "down", "match:zone", "match:phase", "match:win", "match:ping", "blast", "reload" } do
    on(e, function(ev)
        n[e] = (n[e] or 0) + 1
        if e == "match:zone" or e == "match:phase" or e == "match:win" then print(math.floor(time.now), e, ev.what or ev.phase or ev.why, ev.team) end
    end)
end
return function(dt)
    local g = match.now
    if time.now - last > 15 then
        last = time.now
        local t = {}
        for _, p in g.players do
            local q = p.e.pos
            table.insert(t, string.format("%s %.0f,%.0f,%.0f %s", p.name, q.x, q.y, q.z, p.bot and p.bot.why or "-"))
        end
        print(math.floor(time.now), g.s.phase, g.s.score.amber, g.s.score.teal, table.concat(t, " | "))
    end
    if time.now > 120 then
        for k, v in n do print(k, v) end
        for _, p in g.players do print(p.name, p.team, p.loadout, p.kills, p.deaths, p.assists, math.floor(p.damage), p.points) end
        pass("x")
    end
    return {}
end
