-- scene: start
-- time: 90
-- net: players=3 loss=3 delay=60 jitter=10
-- Three people over a middling line against the computer of the server. Runs once in every client.
local net = require("skald/net")
local men = require("men")
local mind = require("mind")
local ball = require("ball")
local real = world:find("ball")
local inside, kicks, far, last = 0, 0, 0, nil
net.on("heard", function(_, what)
    if what == "ball" then kicks += 1 end
end)

return function(dt)
    -- Before the server lets it in, the title is shown
    if net.server then
        if inside > 0 then fail("the connection is gone") end
        if time.now > 20 then fail("20 seconds without a connection") end
        return {}
    end
    local e = net.me and net.me.figure
    local m = e and men.of[e]
    if not m then
        if time.now > 30 then fail("nobody to play with") end
        return {}
    end
    inside += dt
    if last then far += dist(last, e.pos) end
    last = e.pos
    if inside > 60 then
        if #net.players ~= 3 then fail(`{#net.players} players instead of 3`) end
        if kicks < 5 then fail(`only {kicks} kicks in a minute`) end
        if far < 40 then fail(`the own man went only {math.floor(far)} m`) end
        pass(`{net.state.blue} : {net.state.red}, {kicks} kicks, ping {math.floor(net.stats().ping or 0)} ms`)
    end
    -- The thoughts of the computer ask ball.luau, and here nobody works that out
    ball.pos = real.pos
    local h = net.state.holder
    local c = mind.think(m, h and men.of[h], dt)
    return { x = c.x, y = c.y, sprint = c.sprint, shoot = c.shoot or c.tap, pass = c.pass }
end
