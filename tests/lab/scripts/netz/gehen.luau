-- Wie sich eine Figur bewegt. Das läuft auf dem Server für alle und bei jedem Mitspieler für seine eigene Figur, dort
-- auch mehrmals. Deshalb steht alles, was sich die Funktion merkt, in `e.net`.
local net = require("skald/net")
local M = { SPEED = 16.5, WAIT = 1.1 }

-- Wohin ein Fass fliegt: in der Richtung der Kamera, aber im Bogen
function M.aim(dir)
    local up = clamp(math.deg(math.asin(clamp(dir.y, -1, 1))) * 1.1 + 58, 4, 76)
    local side = vector.normalize(v3(dir.x, 0, dir.z))
    return side * math.cos(math.rad(up)) + UP * math.sin(math.rad(up))
end
-- Höhe der Bahn nach `d` Metern bei `up` Grad. Die Luft bremst ein loses Ding um 15 % in der Sekunde
local DRAG = 0.15
local function height(up, d)
    local vx, vy = M.SPEED * math.cos(math.rad(up)), M.SPEED * math.sin(math.rad(up))
    local left = 1 - DRAG * d / vx
    if left <= 0 then return -1e9 end
    return (vy + 9.81 / DRAG) * (1 - left) / DRAG + 9.81 * math.log(left) / DRAG ^ 2
end
-- Neigung der Kamera, bei der ein Fass von `from` in der Schale `to` landet: die steilere der beiden Bahnen.
-- Zu weit: nil
function M.pitch(from, to)
    local d, h = dist(flat(from), flat(to)), to.y - from.y
    local low, high = 50, 86
    while height(low, d) < h do
        low += 1
        if low > 70 then return nil end
    end
    for _ = 1, 20 do
        local mid = (low + high) / 2
        if height(mid, d) > h then low = mid else high = mid end
    end
    return (low - 58) / 1.1
end
function M.hand(e) return e.pos + UP * 1.75 + dir_of(e.yaw) * 0.35 end

function M.walk(e, input, dt, throw)
    local f = e.net
    f.cooldown = math.max(0, f.cooldown - dt)
    if f.down then
        e.vel = v3()
        return
    end
    local ahead = dir_of(input.yaw)
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if input:pressed("attack") and f.cooldown == 0 then
        f.cooldown = M.WAIT
        e:play("werfen", { fade = 0.05 })
        audio:play("swing", { pos = e.pos, vol = 0.5, pitch = 1.2 })
        if net.server then throw(e, M.aim(input.dir)) end
    end
    local aims = f.cooldown > M.WAIT - 0.45
    if aims then
        turn(e, input.yaw, 900, dt)
    elseif amount > 0.1 then
        turn(e, yaw_to(v3(), way), 620, dt)
    end
    if amount < 0.1 then
        e.vel = v3()
    else
        local v = if input:down("sprint") then 5.4 else 3.6
        e.vel = vector.normalize(way) * amount * v * (if aims then 0.5 else 1)
    end
    if input:pressed("jump") and e.grounded then e.jump = 5.2 end
end

return M
