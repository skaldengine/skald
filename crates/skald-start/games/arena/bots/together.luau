-- scene: start
-- time: 90
-- net: players=3 loss=3 delay=60 jitter=10
-- Three people and three bots of the server over a middling line. Runs once in every client.
local net = require("skald/net")
local match = require("skald/match")
local robot = require("robot")
local seen, beat, inside = {}, 0, 0
local function count(k) seen[k] = (seen[k] or 0) + 1 end

on("fire", function(ev) count(if match.now.me and ev.s == match.now.me.s then "own shots" else "shots") end)
on("hurt", function() count("hits") end)
on("match:kill", function() count("kills") end)

return function(dt)
    beat += 1
    local g = match.now
    -- Before the server lets it in, the title is shown
    if net.server then
        if inside > 0 then fail("the connection is gone") end
        if time.now > 20 then fail("20 seconds without a connection") end
        return {}
    end
    if not g or not g.me then return {} end
    -- The waiting room: one press, and it is known that we are ready
    if g.phase == "lobby" then
        return { menu_ok = beat % 40 == 0 and not (g.s.lobby and g.s.lobby.ready[g.me.key]) }
    end
    inside += dt
    if inside > 60 then
        for _, k in { "own shots", "shots", "hits", "kills" } do
            if not seen[k] then fail(`a minute without {k}`) end
        end
        if #g.players ~= 6 then fail(`{#g.players} players instead of 6`) end
        pass(`{g.score.red}:{g.score.blue}, {seen.kills} kills, ping {math.floor(net.stats().ping or 0)} ms`)
    end
    return robot(g, g.me, beat, dt)
end
