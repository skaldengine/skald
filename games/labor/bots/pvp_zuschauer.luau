-- scene: pvp
-- time: 60
-- The person at the screen stops playing and watches the bots: through the eyes of one, from behind, with a free camera
-- and from above, then the next one, and plays again in the end.
local match = require("skald/match")
local online = require("skald/match/online")
local step, since, first, from = "begin", 0, nil, nil
local function to(name)
    step, since = name, 0
end
return function(dt)
    local g = match.now
    if not g then return {} end
    since += dt
    if since > 15 then fail(`15 seconds in step "{step}"`) end
    local v = g.viewer
    if step == "begin" then
        if g.me and g.phase ~= "wait" and #g.players > 6 then
            if not online.watch(true) then fail("nobody can watch here") end
            to("watch")
        end
        return {}
    elseif step == "back" then
        if g.me and not g.viewer then pass("four views, the next player, and back in the match") end
        return {}
    end
    if g.me then fail("somebody who watches still has a figure") end
    if not v or not v.who or since < 1 then return {} end
    local far = dist(cam.pos, v.who.e.pos)
    if step == "watch" then
        if v.way ~= "shoulder" or far > 6 then fail(`the camera is {far} m away, the view is "{v.way}"`) end
        first = v.who
        to("free")
    elseif step == "free" then
        if v.way == "free" then
            from = from or cam.pos
            if since > 2.5 then
                if dist(from, cam.pos) < 2 then fail("the free camera stands still") end
                to("top")
            end
            return { y = 1 }
        end
        return { use = true }
    elseif step == "top" then
        if v.way == "top" then
            if cam.pos.y - v.who.e.pos.y < 6 then fail("from above is not above") end
            to("next")
        end
        return { use = true }
    elseif step == "next" then
        if v.who ~= first then
            to("eyes")
        else
            return { fire = true }
        end
    elseif step == "eyes" then
        if v.way == "eyes" then
            if v.who.alive and far > 2.2 then fail(`the eyes are {far} m away from the figure`) end
            online.watch(false)
            to("back")
        end
        return { use = true }
    end
    return {}
end
