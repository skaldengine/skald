-- scene: pvp
-- time: 90
-- net: players=4 loss=5 delay=80 jitter=20
-- Four people and four bots of the server play the match over a bad line. Every client checks that it sees what the
-- server decides: shots, hits, deaths, returns, score and zone, and that its own weapon counts the same as there.
local match = require("skald/match")
local net = require("skald/net")
local play = require("skald/shooter/play")
local hands = require("pvp/hands")
local seen, beat, wrong, off = {}, 0, 0, 0
local function count(k) seen[k] = (seen[k] or 0) + 1 end

on("fire", function(ev)
    local me = match.now and match.now.me
    count(if me and ev.s == me.s then "my shots" else "shots")
end)
on("hurt", function(ev)
    local me = match.now.me
    count(if me and ev.by == me.s then "my hits" else "hits")
    if ev.by == nil then count("nobody") end
end)
on("match:kill", function(ev) count(if ev.p == match.now.me then "my deaths" else "kills") end)
on("match:spawn", function(ev) count(if ev.p == match.now.me then "my returns" else "returns") end)
on("match:zone", function(ev) count(ev.what) end)
on("match:phase", function(ev) count(ev.phase) end)
on("ability", function(ev) count(`trick {ev.phase}`) end)
on("reload", function() count("reloads") end)

return function(dt)
    local g, t = match.now, time.now
    -- Until the server lets it in, everybody plays alone
    if net.server then
        if seen.live then fail("the connection is gone") end
        return {}
    end
    if not g or not g.me then
        if t > 15 then fail("15 seconds without on own figure") end
        return {}
    end
    beat += 1
    local s = g.me.s
    if s.e.pos.y < -3 or math.abs(s.e.pos.x) > 23 then fail(`outside of the hall at {s.e.pos}`) end
    -- The own magazine against that of the server, once everything on the way has arrived
    local a, f = s.arms, s.e.net
    if g.me.alive and a.since > 0.6 and a.reload <= 0 and a.equip <= 0 and not f.loads then
        count("looks")
        if a.mags[a.at] ~= f.mag or a.at ~= f.slot then wrong += 1 end
    end
    if g.me.alive ~= not f.down then off += dt end
    if t > 80 and not seen.done then
        seen.done = true
        for _, k in { "my shots", "shots", "my hits", "hits", "kills", "returns", "taken", "live", "reloads" } do
            if not seen[k] then fail(`80 seconds without "{k}"`) end
        end
        if #g.players ~= 8 then fail(`{#g.players} players in the match instead of 8`) end
        if (g.score.amber or 0) + (g.score.teal or 0) == 0 then fail("nobody has a point") end
        local kills, deaths = 0, 0
        for _, p in g.players do
            kills += p.kills
            deaths += p.deaths
        end
        if kills == 0 or kills > deaths then fail(`the table shows {kills} kills and {deaths} deaths`) end
        if wrong > (seen.looks or 0) * 0.1 then fail(`the magazine was wrong in {wrong} of {seen.looks} looks`) end
        if off > 4 then fail(`{math.floor(off * 10) / 10} s dead or alive other than on the server`) end
        pass(
            `{g.score.amber}:{g.score.teal}, {kills} kills, shots {seen["my shots"]}+{seen.shots}, `
                .. `hits {seen["my hits"]}+{seen.hits}, magazine wrong {wrong}/{seen.looks}, `
                .. `ping {math.floor(net.stats().ping or 0)} ms`
        )
    end
    if not g.me.alive or play.held then return {} end
    return hands(g, beat, dt)
end
