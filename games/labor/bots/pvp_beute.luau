-- scene: pvp_beute
-- time: 130
-- net: players=4 loss=5 delay=80 jitter=20
-- Four people and four bots of the server look for guns over a bad line until one is left. Every client checks that it
-- sees what lies around, that its own bag, guns and rounds are those of the server, that using and putting down arrive,
-- that the others show the guns they found, and that the circle and all places are known in the end.
local match = require("skald/match")
local net = require("skald/net")
local ring = require("skald/match/ring")
local loot = require("skald/match/loot")
local items = require("skald/match/items")
local bag = require("skald/match/bag")
local play = require("skald/shooter/play")
local hands = require("pvp/hands")
local seen, beat, looks, wrong, off = {}, 0, 0, 0, 0
local live, step, since, have = 0, "wait", 0, 0
local want, tired, vain = nil, 0, {}
local function count(k) seen[k] = (seen[k] or 0) + 1 end

on("match:ring", function(ev) count(`circle {ev.what}`) end)
on("match:place", function() count("places") end)
on("match:kill", function(ev) count(if ev.weapon == ring.weapon then "outside" else "kills") end)

-- have: so many of what the step is about there were before
local function to(name, n)
    step, since, have = name, 0, n or 0
end
-- Puts down one of two bandages, then puts on the plate it began with. Both only happen on the server
local function try(g, me, dt)
    since += dt
    if step == "wait" and live > 1 then
        to("toss", bag.count(me, "bandage"))
        if have < 2 then fail(`begins with {have} bandages instead of 2`) end
        g:toss("bandage", 1)
    elseif step == "toss" then
        if bag.count(me, "bandage") < have then
            to("plate", bag.count(me, "plate"))
            g:use("plate")
        elseif since > 2 then
            fail(`put down one of {have} bandages and still has them all`)
        end
    elseif step == "plate" then
        if me.s.busy then seen.busy = true end
        if bag.count(me, "plate") < have then
            if not seen.busy then fail("put on a plate without having the hands full") end
            to("done")
        elseif since > 5 then
            fail("the plate is not on after 5 seconds")
        end
    end
end
-- What has to be the same here and there
local function look(g, me, dt)
    local a, f = me.s.arms, me.e.net
    local used, room = items.used(g.cfg, me.bag.items), bag.room(g, me)
    if used > room then fail(`carries {used} of {room}`) end
    if table.concat(a.list, ",") ~= f.arms then off += dt end
    if #a.list > 1 then seen.gun = true end
    if a.since > 0.6 and a.reload <= 0 and a.equip <= 0 and not f.loads and not f.busy then
        looks += 1
        if a.at ~= f.slot or a.mags[a.at] ~= f.mag or a.stock[a.at] ~= f.stock then wrong += 1 end
    end
end
-- The nearest thing it has a use for. What it does not reach within some seconds, it leaves alone
local function goal(g, me, dt)
    tired -= dt
    if want and (not want.e.alive or tired <= 0) then
        if want.e.alive then vain[want.e.id] = true end
        want = nil
    end
    if not want and beat % 15 == 0 then
        for _, x in loot.around(g, me.e.pos, 30) do
            if not vain[x.e.id] and not ring.past(g, x.pos) and bag.takes(g, me, x.name, x.n, false) > 0 then
                want, tired = x, 8
                break
            end
        end
    end
    local s = g.s.ring
    if s and (s.closing or s.left < 5) and dist(me.e.pos, s.to) > s.r1 then return { pos = s.to } end
    return if want then { pos = want.pos, exact = true } elseif s then { pos = s.to } else nil
end
local function finish(g)
    local m, n = g.s.mode, 0
    for _, place in m.place do
        if place > 0 then n += 1 end
    end
    if g.s.why ~= "last" then fail(`the match ends by {g.s.why}`) end
    if m.of < 8 or n ~= m.of then fail(`{n} of {m.of} have a place`) end
    -- Whoever fell early or saw a short match has less to tell
    local all = { lies = true, places = true, ["guns of others"] = step == "done" }
    all["circle closes"], all["circle closed"] = live > 24, live > 34
    for k, due in all do
        if due and not seen[k] then fail(`the end, and never "{k}"`) end
    end
    if wrong > looks * 0.15 then fail(`the rounds were wrong in {wrong} of {looks} looks`) end
    if off > 3 then fail(`{math.floor(off * 10) / 10} s with other guns than on the server`) end
    pass(
        `place {g.mode.placed(g, g:side(g.me)) or 0} of {m.of}, {seen.kills or 0} kills, {seen.outside or 0} outside, `
            .. `{if seen.gun then "a gun" else "no gun"}, rounds wrong {wrong}/{looks}, `
            .. `ping {math.floor(net.stats().ping or 0)} ms`
    )
end

return function(dt)
    local g = match.now
    -- Until the server lets it in, everybody plays alone
    if net.server then
        if live > 0 then fail("the connection is gone") end
        return {}
    end
    if not g or not g.me then
        if time.now > 15 then fail("15 seconds without an own figure") end
        return {}
    end
    beat += 1
    local me = g.me
    if g.phase == "over" then
        finish(g)
        return {}
    end
    if g.phase ~= "live" then return {} end
    live += dt
    if live > 95 then fail("the circle does not end the match") end
    if #world:all("match_loot") > 15 then seen.lies = true end
    for _, p in g.players do
        if p ~= me and #p.s.arms.list > 1 then seen["guns of others"] = true end
    end
    if not me.alive then return {} end
    if not me.bag then
        if live > 2 then fail("no bag 2 seconds after the start") end
        return {}
    end
    look(g, me, dt)
    if step ~= "done" then
        try(g, me, dt)
        return {}
    end
    if play.held then return {} end
    return hands(g, beat, dt, me, goal(g, me, dt))
end
