-- scene: start
-- time: 600
-- One person alone: takes the first line of the title, plays a whole match with the head of the computer, and starts
-- another one.
local net = require("skald/net")
local men = require("men")
local mind = require("mind")
local ball = require("ball")
local touch = require("touch")
local beat, still, where, score = 0, 0, v3(), nil

return function(dt)
    beat += 1
    local S = net.state
    if S.phase == "title" then
        if time.now > 20 then fail("no match after 20 seconds at the title") end
        return { menu_ok = beat % 20 == 0 }
    end
    if score then
        -- The first match is over: again
        if S.phase == "over" then
            if time.now > score.at + 15 then fail("no second match") end
            return { pass = beat % 30 == 0 }
        end
        if S.blue + S.red > 0 then fail("the second match does not begin with 0 : 0") end
        pass(`{score.text} after {math.floor(score.at)} seconds`)
        return {}
    end
    if S.phase == "over" then
        score = { text = `{S.blue} : {S.red}`, at = time.now }
        return {}
    end
    -- Nobody may get stuck with the ball, and it may not get stuck without them
    if dist(where, ball.pos) > 0.6 then
        where, still = ball.pos, 0
    end
    still += dt
    if still > 15 then fail(`the ball lies at {where} for 15 seconds, {if touch.holder then "held" else "free"}`) end
    if math.abs(ball.pos.x) > 19.2 or math.abs(ball.pos.z) > 11.1 then fail(`the ball is outside at {ball.pos}`) end
    if time.now > 560 then fail(`still {S.blue} : {S.red}, {S.left} seconds left`) end
    local m = net.me.figure and men.of[net.me.figure]
    if not m then fail("nobody to play with") end
    local c = mind.think(m, touch.holder, dt)
    return { x = c.x, y = c.y, sprint = c.sprint, shoot = c.shoot or c.tap, pass = c.pass }
end
