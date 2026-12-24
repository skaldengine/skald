-- scene: flach_netz_oben
-- net: players=2 loss=4 delay=80 jitter=16
-- time: 60
-- 2D von oben über eine schlechte Leitung: Zwei Funken färben zusammen zehnmal einen Kristall um, rollen dabei und
-- stoßen durch die Kisten in der Mitte. Keiner darf in einem Felsen stecken, und die Kisten müssen sich bewegt haben.
local net = require("skald/net")
local woke, moved = 0, false
local crates, home = world:all("flach_crate"), {}
for _, c in crates do
    home[c] = c.pos
end
net.on("flach_wake", function() woke += 1 end)
net.on("closed", function(why) fail("the connection ended: " .. why) end)

-- Erst durch die Mitte, damit die Kisten etwas zu tun bekommen
local through = false
local function goal(e)
    if not through then
        local mid = v2(12, if net.me.id == 1 then 7.4 else 4.8)
        through = vector.magnitude(mid - e.pos) < 0.8 or time.now > 15
        return mid
    end
    local best, far
    for _, c in world:all("flach_crystal") do
        local d = vector.magnitude(c.pos - e.pos)
        if c.net.by ~= net.me.id and (not far or d < far) then
            best, far = c.pos + v2(0, 0.4), d
        end
    end
    return best or e.pos
end
return function()
    local e = net.me and net.me.figure
    if not e or not net.online then
        if time.now > 20 then fail("no figure after 20 s") end
        return {}
    end
    for _, c in crates do
        moved = moved or vector.magnitude(c.pos - home[c]) > 0.3
    end
    local at = e.pos
    if at.x < 1.2 or at.y < 1.2 or at.x > 22.8 or at.y > 11.8 then
        fail(`the figure is inside the rock at {math.floor(at.x)}, {math.floor(at.y)}`)
    end
    if woke >= 10 and moved then
        pass(`{woke} crystals, corrections {net.stats().corrections}`)
    elseif time.now > 55 then
        fail(`only {woke} crystals in 55 s, the crates moved: {moved}`)
    end
    local to = goal(e) - e.pos
    local far = vector.magnitude(to)
    if far < 0.15 then return { x = 0, y = 0 } end
    return { x = to.x / far, y = to.y / far, dodge = math.floor(time.now * 2) % 5 == 0 }
end
