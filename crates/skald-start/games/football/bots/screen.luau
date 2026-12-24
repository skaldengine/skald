-- scene: start
-- time: 90
-- Two at one keyboard: the second one comes in with the arrows' half, both play in one team, and the second one leaves.
local net = require("skald/net")
local men = require("men")
local mind = require("mind")
local people = require("people")
local touch = require("touch")
local beat, both, gone = 0, 0, 0

local function hands(n, dt)
    local who = net.person(n)
    local m = who and who.figure and men.of[who.figure]
    if not m then return {} end
    local c = mind.think(m, touch.holder, dt)
    return { x = c.x, y = c.y, sprint = c.sprint, shoot = c.shoot or c.tap, pass = c.pass }
end

-- What the first one does counts for the menus too
local function both_of(one, two)
    local out = table.clone(one)
    out.keys, out.keys2 = one, two
    return out
end

return function(dt)
    beat += 1
    if net.state.phase == "title" then
        if time.now > 20 then fail("no match after 20 seconds at the title") end
        return both_of({ menu_ok = beat % 20 == 0 }, {})
    end
    if #people.list == 1 then
        if both == 0 then
            if time.now > 40 then fail("the second person cannot join") end
            return both_of({}, { join = beat % 30 == 0 })
        end
        gone += dt
        if gone < 3 then return {} end
        if not net.me.figure then fail("the first person has nobody after the second one left") end
        pass(`{net.state.blue} : {net.state.red} with two people`)
        return {}
    end
    both += dt
    local a, b = net.me, net.person(2)
    if both > 2 then
        if not b or not b.figure then fail("the second person has no man") end
        if a.figure == b.figure then fail("two people play the same man") end
        if men.of[a.figure].team ~= men.of[b.figure].team then fail("they are not in one team") end
    end
    if both > 45 then fail("the second person could not leave") end
    if both > 40 then return both_of({}, { join = beat % 30 == 0 }) end
    return both_of(hands(1, dt), hands(2, dt))
end
