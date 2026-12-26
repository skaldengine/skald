-- scene: pvp_village
-- time: 420
-- N on the large map: 32 without teams, everybody with a machete. Plays with keys and mouse like a person, picks up
-- what lies around, uses it, and watches the others afterwards. Fails if nobody finds a gun, if a bag holds more than
-- fits in, if somebody stays outside the circle without harm, or if the round does not end with places for everybody.
local match = require("skald/match")
local ring = require("skald/match/ring")
local items = require("skald/match/items")
local bag = require("skald/match/bag")
local play = require("skald/shooter/play")
local hands = require("pvp/hands")
local seen, beat, places, since = {}, 0, {}, 0
local function count(k, n) seen[k] = (seen[k] or 0) + (n or 1) end

on("match:loot", function(ev)
    count(ev.what)
    if match.now.cfg.items[ev.item].kind == "weapon" then count(`guns {ev.what}`) end
end)
on("match:item", function(ev)
    if ev.what == "used" then count("used") end
end)
on("match:ring", function(ev) count(`circle {ev.what}`) end)
on("match:place", function(ev)
    if places[ev.team] then fail(`{ev.team} got two places`) end
    places[ev.team] = ev.place
end)
on("match:kill", function(ev) count(if ev.weapon == ring.weapon then "outside" else "kills") end)

-- What has to be true at every moment
local function look(g)
    for _, p in g.players do
        if not p.alive then continue end
        if not p.bag then fail(`{p.name} has no bag`) end
        local used, room = items.used(g.cfg, p.bag.items), bag.room(g, p)
        if used > room then fail(`{p.name} carries {used} of {room}`) end
        if #bag.found(p) > g.cfg.bag.places then fail(`{p.name} carries too many guns`) end
        for i, name in p.s.arms.list do
            local feeds, sum = items.ammo(g.cfg, name), 0
            for _, n in feeds do
                sum += p.bag.items[n] or 0
            end
            local n = p.s.arms.stock[i]
            if #feeds > 0 and n > sum then fail(`{p.name} has {n} rounds from {sum}`) end
        end
        local mid = ring.past(g, p.e.pos)
        if mid and mid > 60 and g.s.ring.i > 3 then fail(`{p.name} stands {math.floor(mid)} m outside and lives`) end
    end
end
local lay = 0
return function(dt)
    local g = match.now
    if not g then return {} end
    beat += 1
    if g.cfg.name ~= "village_last" then
        if beat > 600 then fail("N does not start the other match") end
        return { match = beat % 60 == 30 }
    end
    since += dt
    if lay == 0 and g.lies then
        lay = #g.lies
        if lay < 100 then fail(`only {lay} things lie around`) end
        -- For a person the circle takes its time, here it hurries
        for _, x in g.cfg.ring do
            x.wait, x.close = x.wait * 0.45, x.close * 0.6
        end
        g.s.ring.left *= 0.45
    end
    if g.phase == "live" and beat % 30 == 0 then look(g) end
    if since > 20 and #g.players < 32 then fail(`only {#g.players} of 32 play`) end
    if g.phase == "over" then
        local n = 0
        for _ in places do
            n += 1
        end
        if g.s.why ~= "last" or n ~= 31 then fail(`ends by {g.s.why} with {n} places`) end
        if not seen["guns taken"] or seen["guns taken"] < 10 then fail("hardly anybody found a gun") end
        if not seen.dropped and not seen.used then fail("nobody used or put down anything") end
        if not seen["circle closed"] then fail("the circle never closed") end
        local all = {}
        for k, v in seen do
            table.insert(all, `{k} {v}`)
        end
        table.sort(all)
        pass(`{math.floor(g.s.clock)} s left on the table, {lay} things, {table.concat(all, ", ")}`)
    end
    local me = g.me
    if not me or not me.alive or play.held then return {} end
    local c = hands(g, beat, dt)
    -- What is left of a person who also looks into the bag
    c.item_1, c.item_2, c.item_3 = beat % 240 == 10, beat % 240 == 20, beat % 240 == 30
    c.bag = beat % 900 < 2
    c.use = c.use or beat % 45 == 0
    c.match = false
    return c
end
