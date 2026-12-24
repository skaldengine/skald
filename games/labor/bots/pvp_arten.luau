-- scene: pvp
-- time: 800
-- The other matches of the arena, with keys and mouse like a person: flags are taken, brought home and returned, the
-- charge is planted, defused or goes off, and the sides change.
local match = require("skald/match")
local online = require("skald/match/online")
local play = require("skald/shooter/play")
local hands = require("pvp/hands")
local seen, beat, told = {}, 0, {}
local function count(k) seen[k] = (seen[k] or 0) + 1 end

on("match:flag", function(ev) count(`flag {ev.what}`) end)
on("match:bomb", function(ev)
    count(`charge {ev.what}`)
    if ev.p and ev.what == "planted" and ev.p.team ~= match.modes.bomb.attackers(match.now) then
        fail(`{ev.p.name} planted for the wrong side`)
    end
end)
on("match:win", function(ev) count(`win by {ev.why}`) end)
on("match:kill", function() count("kills") end)

local function next_match(line)
    table.insert(told, line)
    online.next()
end
-- Something somebody carries hangs on them, everything else is where the rules say
local function look(g)
    local m = g.s.mode
    for i, f in m.flags or {} do
        local t = g.things and g.things[i]
        if not t then return fail("a flag without a model") end
        if (f.state == "carried") ~= (t.back ~= nil) then fail(`flag {i} is {f.state} but the model is not`) end
        if f.state == "carried" and dist(t.e.pos, f.pos) > 2.5 then fail("the flag does not follow who carries it") end
    end
end
local flags, swapped, since = nil, false, 0
return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    beat += 1
    since += dt
    if beat == 2 then online.next() end
    if beat > 4 then
        if g.phase == "live" then look(g) end
        local name = g.cfg.name
        if name == "depot_flag" then
            if seen["flag captured"] and seen["flag taken"] and (seen["flag returned"] or since > 240) then
                flags, since = true, 0
                next_match(`flags {g.score.amber}:{g.score.teal}`)
            elseif since > 150 and not seen["flag captured"] then
                -- Late: whoever carries a flag stays alive, so that one comes home however well they fight
                for _, p in g.players do
                    if p.alive and p.s.carries then p.s.s.shield = 1 end
                end
            end
            if since > 300 then
                fail(`300 seconds without a captured flag, taken {seen["flag taken"] or 0} times`)
            end
        elseif name == "depot_charge" then
            -- Late rounds: the player gets the charge and stays alive with it, so that planting by key is tried too
            local m, me = g.s.mode, g.me
            local ended = seen["charge defused"] or seen["charge exploded"]
            if since > 90 and not ended and me.team == match.modes.bomb.attackers(g) then
                if g.phase == "freeze" then m.by = me.key end
                if m.by == me.key then me.s.s.shield = 1 end
                if m.state == "planted" then m.fuse = math.min(m.fuse, 4) end
            end
            swapped = swapped or g.s.swapped
            if seen["charge planted"] and ended and swapped then
                if not flags then fail("the flags were never played") end
                local all = {}
                for k, n in seen do
                    table.insert(all, `{k} {n}`)
                end
                table.sort(all)
                pass(`{table.concat(told, ", ")}, rounds {g.wins.amber}:{g.wins.teal}, {table.concat(all, ", ")}`)
            elseif since > 420 then
                fail("420 seconds without a charge that was planted and then went off or was defused")
            elseif g.phase == "over" then
                g:begin()
            end
        end
    end
    if not g.me.alive or play.held then return {} end
    return hands(g, beat, dt)
end
