-- scene: start
-- time: 420
-- Bot for `skald test`: starts at the title, plays one match alone with five bots, and looks whether guns, hits, deaths
-- and points do what they should.
local match = require("skald/match")
local robot = require("robot")
local seen, beat = {}, 0
local function count(k) seen[k] = (seen[k] or 0) + 1 end

on("fire", function(ev) count(if ev.s == match.now.me.s then "own shots" else "shots") end)
on("hurt", function() count("hits") end)
on("reload", function() count("reloads") end)
on("match:kill", function() count("kills") end)
on("match:spawn", function() count("returns") end)

return function(dt)
    beat += 1
    local g = match.now
    -- The title: the first entry is Play
    if not g or not g.me then
        if time.now > 20 then fail("no match after 20 seconds at the title") end
        return { menu_ok = beat % 30 == 0 }
    end
    if #g.players ~= 6 and time.now > 25 then fail(`{#g.players} players instead of 6`) end
    for _, p in g.players do
        if p.e.pos.y < -2 then fail(`{p.name} fell through the floor at {p.e.pos}`) end
    end
    if g.phase == "over" then
        for _, k in { "own shots", "shots", "hits", "reloads", "kills", "returns" } do
            if not seen[k] then fail(`a whole match without {k}`) end
        end
        pass(`{g.score.red}:{g.score.blue} after {math.floor(time.now)} s, {seen.kills} kills`)
    end
    return robot(g, g.me, beat, dt)
end
