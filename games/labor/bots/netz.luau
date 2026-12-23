-- scene: netz
-- net: players=4 loss=5 delay=80 jitter=16
-- time: 150
-- Bot for `skald test`: four players on a bad line. Each throws kegs over the wall until one side has won. Fails if a
-- player is thrown out, if the gate does not open for a player, or if somebody never gets a keg into the fire in time.
local net = require("skald/net")
local gehen = require("netz/gehen")
local seen, won, opened, asked = 0, nil, false, false
net.on("netz_point", function() seen += 1 end)
net.on("state", function(name, new)
    if name == "netz_won" and new ~= "none" then won = new end
    if name == "netz_open" and new then opened = true end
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
    if won and opened and time.now > 6 then
        pass(`{won} won, {seen} kegs in the fire, corrections {net.stats().corrections}`)
    end
    if time.now > 140 then fail(`only {seen} kegs hit in 140 s, winner {won}, gate opened {opened}`) end
    -- Einer geht zuerst zum Tor und macht es auf
    if net.me.id == 1 and not opened then
        local to = flat(-e.pos)
        if vector.magnitude(to) < 4.6 then
            asked = not asked
            return { use = asked }
        end
        local r = look(yaw_to(v3(), to), 8)
        r.y = 1
        return r
    end
    local goal = world:find(if e.net.team == "blue" then "fire_green" else "fire_blue").pos + UP * 2.05
    local from = gehen.hand(e)
    local d, h, v2 = dist(flat(from), flat(goal)), goal.y - from.y, gehen.SPEED ^ 2
    local root = v2 * v2 - 9.81 * (9.81 * d * d + 2 * h * v2)
    local yaw = yaw_to(e.pos, goal)
    if root < 0 or d > 21 then
        local r = look(yaw, 8)
        r.y = 1
        return r
    end
    local up = math.deg(math.atan((v2 + math.sqrt(root)) / (9.81 * d)))
    local dir = vector.normalize(cam.target - cam.pos)
    local now = math.deg(math.asin(dir.y))
    local want = (up - 58) / 1.1
    local off = wrap(yaw_to(v3(), dir) - yaw)
    local r = { look_x = clamp(off, -9, 9), look_y = clamp(now - want, -6, 6) }
    r.attack = math.abs(off) < 1 and math.abs(now - want) < 1 and math.floor(time.now * 4) % 2 == 0
    return r
end
