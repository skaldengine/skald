-- scene: start
-- time: 240
-- Bot for `skald test`: drives the race with wheel and pedals like a player and has to finish it, not last.
local player = world:find("player")
local far, since = 0, 0

on("finished", function(ev)
    local best = player.car.best or 0
    if ev.place == 5 then fail(`last, best lap {string.format("%.1f", best)} s`) end
    pass(`place {ev.place} after {math.floor(time.now)} s, best lap {string.format("%.1f", best)} s`)
end)

-- How much the road turns between here and `ahead` metres further on, in degrees
local function bend(car, ahead)
    local a, b = world:track_at(car.along, 0), world:track_at(car.along + ahead * 0.5, 0)
    local c = world:track_at(car.along + ahead, 0)
    return math.abs(wrap(yaw_to(b, c) - yaw_to(a, b)))
end
-- Where across the road to aim: the middle, or past a slower kart on the side where it leaves more room
local function side(car)
    for _, e in world:all("car") do
        local other = e.car
        local ahead = if e ~= player and other then other.total - car.total else 0
        if ahead > 0 and ahead < 14 and other.across and other.speed < car.speed + 1 then
            return if other.across > 0 then -2.4 else 2.4
        end
    end
    return 0
end
return function(dt)
    local car = player.car
    since += dt
    if car.total > far + 2 then
        far, since = car.total, 0
    end
    if since > 15 then fail(`stuck at {player.pos}`) end
    -- Aim at a point on the road, further away the faster it goes
    local at = world:track_at(car.along + 4 + math.max(car.speed, 0) * 0.45, side(car))
    local off = wrap(yaw_to(player.pos, at) - player.yaw)
    -- Slower before corners, and much slower when it points somewhere else: on grass at full speed it would never turn
    local top = clamp(24 - bend(car, 10 + car.speed) * 0.22 - math.max(math.abs(off) - 15, 0) * 0.3, 6, 30)
    return {
        x = clamp(-off / 16, -1, 1),
        throttle = car.speed < top,
        brake = car.speed > top + 2,
    }
end
