-- scene: net
-- net: players=4 loss=5 delay=80 jitter=16
-- time: 150
-- Bot for `skald test`: four players on a bad line. Each throws kegs over the wall until one side has won, at least 30
-- seconds. Fails if a player is thrown out, if the gate does not open for a player, or if nobody wins in time.
local net = require("skald/net")
local stride = require("net/stride")
local seen, won, opened = 0, nil, false
net.on("net_point", function() seen += 1 end)
net.on("state", function(name, new)
    if name == "net_won" and new ~= "none" then won = new end
    if name == "net_open" and new then opened = true end
end)
net.on("closed", function(why) fail("the connection ended: " .. why) end)

local function look(yaw, pitch)
    local camera = require("skald/camera")
    return { look_x = clamp(wrap(camera.yaw - yaw), -9, 9), look_y = clamp(pitch - camera.pitch, -6, 6) }
end
return function()
    local e = net.me and net.me.figure
    if not e or not net.online then
        if time.now > 20 then fail("no figure after 20 s") end
        return {}
    end
    if won and opened and time.now > 30 then
        pass(`{won} won, {seen} kegs in the fire, corrections {net.stats().corrections}`)
    elseif time.now > 140 then fail(`only {seen} kegs hit in 140 s, winner {won}, gate opened {opened}`) end
    if net.me.id == 1 and not opened then
        local mid = v3(if e.pos.x < 0 then -8 else 8, 0, 0)
        local to = flat((if math.abs(e.pos.z) > 1 then mid else v3()) - e.pos)
        if vector.magnitude(flat(e.pos)) < 4.6 then
            return { use = math.floor(time.now * 2) % 4 == 0 }
        end
        local r = look(yaw_to(v3(), to), 8)
        r.y = 1
        return r
    end
    local goal = world:find(if e.net.team == "blue" then "fire_green" else "fire_blue").pos + UP * 2.05
    local want = stride.pitch(stride.hand(e), goal)
    local yaw = yaw_to(e.pos, goal)
    if not want then
        local r = look(yaw, 8)
        r.y = 1
        return r
    end
    local dir = vector.normalize(cam.target - cam.pos)
    local now = math.deg(math.asin(dir.y))
    local off = wrap(yaw_to(v3(), dir) - yaw)
    local r = { look_x = clamp(off, -9, 9), look_y = clamp(now - want, -6, 6) }
    r.attack = math.abs(off) < 1 and math.abs(now - want) < 1 and math.floor(time.now * 4) % 2 == 0
    return r
end
