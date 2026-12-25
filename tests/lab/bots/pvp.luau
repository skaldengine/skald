-- scene: pvp
-- time: 420
-- Plays a match with keys and mouse like a person: goes for the middle, aims, shoots, reloads, throws, changes weapon,
-- view and equipment. Fails if guns, zone, deaths, replay or the table of kills do not do what they should.
local shooter = require("skald/shooter")
local match = require("skald/match")
local play = require("skald/shooter/play")
local seen, names = {}, {}
local function count(k, n) seen[k] = (seen[k] or 0) + (n or 1) end

on("fire", function(ev)
    count("shots")
    if ev.s == match.now.me.s then count("my shots") end
    names[ev.weapon.name or ev.weapon] = true
end)
on("hurt", function() count("hits") end)
on("reload", function() count("reloads") end)
on("blast", function() count("blasts") end)
on("match:kill", function(ev) count(if ev.by and ev.by ~= ev.p then "kills" else "accidents") end)
on("match:zone", function(ev) count(ev.what) end)
on("match:ping", function() count("pings") end)
on("match:win", function() count("wins") end)
on("match:ranked", function(ev)
    count("ranked")
    local x = require("skald/match/ranks").of(match.now.me.name)
    if #ev.changes ~= 1 or not x or x.games ~= 1 or x.rating == 1000 then
        fail("the match did not count for the ranking")
    end
end)
on("match:phase", function(ev) count(ev.phase) end)

local hands = require("pvp/hands")
local beat = 0
return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    local s, t = g.me.s, time.now
    beat += 1
    if tape.time then count("replayed") end
    if s.e.pos.y < -3 then fail("the player fell out of the hall") end
    for _, p in g.players do
        if p.e.pos.y < -3 or math.abs(p.e.pos.x) > 23 then fail(`{p.name} left the hall at {p.e.pos}`) end
    end
    if g.phase == "over" and not seen.done then
        seen.done = true
        for _, k in { "shots", "my shots", "hits", "reloads", "blasts", "kills", "taken", "pings", "replayed" } do
            if not seen[k] then fail(`a whole match without {k}`) end
        end
        local kills, deaths, all = 0, 0, {}
        for _, p in g.players do
            kills += p.kills
            deaths += p.deaths
        end
        for n in names do table.insert(all, n) end
        table.sort(all)
        if kills > deaths then fail(`{kills} kills but only {deaths} deaths`) end
        seen.told = `{g.score.amber}:{g.score.teal} after {math.floor(t)} s, {kills} kills, `
            .. `{seen["my shots"]} of {seen.shots} shots by the player, weapons: {table.concat(all, ", ")}`
    end
    -- The match begins again by itself
    if seen.done and g.phase == "warmup" then
        if seen.ranked ~= 1 then fail("the end of a match did not reach the ranking") end
        pass(seen.told)
    end
    if not g.me.alive or play.held then return {} end

    return hands(g, beat, dt)
end
