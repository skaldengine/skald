-- scene: flach_netz
-- net: players=2 loss=4 delay=80 jitter=16
-- time: 110
-- 2D über eine schlechte Leitung: Zwei Ritter fangen fünfmal das Irrlicht, einmal oben, wohin nur der Aufzug geht.
-- Wer auf dem Aufzug steht, muss auch beim Mitspieler auf ihm stehen, und jeder sieht den anderen gehen.
local net = require("skald/net")
local lift, wisp = world:find("flach_lift"), world:find("flach_wisp")
local caught, rode, walked = 0, 0, false
net.on("flach_catch", function() caught += 1 end)
net.on("closed", function(why) fail("the connection ended: " .. why) end)

-- Wohin, und muss er dafür springen?
local function way(at)
    local goal = wisp.pos
    if goal.y > 3.6 and at.y < 2.7 then
        -- Neben dem Schacht warten, bis der Aufzug unten ist
        local inside = at.x > 12.3 and at.x < 13.7
        return if inside or lift.pos.y < 0.65 then 13 - at.x else 11.7 - at.x, false
    end
    if goal.y < 3.6 and at.y > 2.7 then return -1, false end
    local x = goal.x - at.x
    return x, math.abs(x) < 0.9 and goal.y - at.y > 1.9
end
return function()
    local e = net.me and net.me.figure
    if not e or not net.online then
        if time.now > 20 then fail("no figure after 20 s") end
        return {}
    end
    if e.ground == lift then
        rode += 1
        local off = math.abs(e.pos.y - lift.pos.y - 0.2)
        if off > 0.05 then fail(`the figure is {math.floor(off * 100)} cm away from the lift it stands on`) end
    end
    local near = false
    for _, o in world:all("flach_knight") do
        if o ~= e then
            walked = walked or o.clip == "walk"
            near = near or vector.magnitude(o.pos - e.pos) < 1
        end
    end
    if caught >= 5 and walked then
        pass(`{caught} catches, {rode} pictures on the lift, corrections {net.stats().corrections}`)
    elseif time.now > 105 then
        fail(`only {caught} catches in 105 s, the other one walks: {walked}`)
    end
    local x, up = way(e.pos)
    return {
        x = if math.abs(x) < 0.12 then 0 else math.sign(x),
        y = 0,
        jump = up and math.floor(time.now * 3) % 2 == 0,
        attack = near and math.floor(time.now * 4) % 8 == 0,
    }
end
