-- scene: start
-- time: 90
-- Two at one screen: takes "Split screen" at the title, one plays with keys and mouse, the other one with a gamepad,
-- and the second one leaves again.
local match = require("skald/match")
local robot = require("robot")
local KEYS = { "menu_down", "menu_down", "menu_down", "menu_ok" } -- the way through the title
local beat, both, gone = 0, 0, 0

-- What the first one does, and the second one with the gamepad
local function hands(one, two)
    local out = table.clone(one)
    out.keys, out.pad1 = one, two
    return out
end

return function(dt)
    beat += 1
    local g = match.now
    if not g or not g.me then
        if time.now > 20 then fail("no match after 20 seconds at the title") end
        local key = beat % 20 == 0 and KEYS[beat // 20 - 1]
        return hands(if key then { [key] = true } else {}, {})
    end
    if #g.locals == 2 then
        if gone > 0 then fail("the second person is back") end
        if cam.views ~= 2 then fail(`two people and {cam.views} pictures`) end
        both += dt
        if both > 45 then fail("the second person could not leave") end
        if both > 40 then return hands({}, { join = beat % 30 == 0 }) end
        return hands(robot(g, g.locals[1], beat, dt), robot(g, g.locals[2], beat + 450, dt))
    end
    if both == 0 then
        if time.now > 25 then fail("the gamepad did not join") end
        return hands({}, {})
    end
    gone += dt
    if cam.views ~= 1 then fail(`one person and {cam.views} pictures`) end
    if gone > 2 then pass("two at one screen, then one again") end
    return hands({}, {})
end
