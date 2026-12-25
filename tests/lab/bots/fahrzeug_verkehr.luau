-- scene: fahrzeug_verkehr
-- time: 200
-- Bot for `skald test`: the car of the lab drives through the traffic for three minutes. The number of cars stays the
-- same, they move, most of them stay whole, nobody leaves the road, and the traffic light shows every colour.
local traffic = world:traffic()
local car = world:find("player").car
local many, seen, clock = traffic.count, {}, 0
local last, way, slow, wrecks = car.pos, 0, 0, {}

local function list()
    for _, e in traffic.cars do
        local c = e.car
        local l = traffic:lane(c.pos, c.forward)
        local off = if l then l.away else "none"
        print(`  {c.make} at {c.pos}, {string.format("%.1f", c.speed)} m/s, damage {c.damage}, lane {off}`)
    end
end
return function()
    clock += 1
    way += vector.magnitude(car.pos - last)
    last = car.pos
    slow = if car.speed < 0.5 then slow + 1 / 60 else 0
    local color = traffic:light(v3(-30, world:ground(-30, 0), 0), v3(1, 0, 0))
    if color then seen[color] = true end
    if clock % 60 ~= 0 then return {} end
    if traffic.count ~= many then fail(`there were {many} cars, now {traffic.count}`) end
    if car.pos.y < world:ground(car.pos.x, car.pos.z) - 1.5 then fail(`the player is under the ground at {car.pos}`) end
    for _, e in traffic.cars do
        local c = e.car
        if c.damage > 0.1 and not wrecks[e.id] then
            wrecks[e.id] = true
            print(`{string.format("%.0f", time.now)} s: {c.make} is damaged at {c.pos}`)
        end
        if c.pos.y < world:ground(c.pos.x, c.pos.z) - 1.5 then fail(`{c.make} is under the ground at {c.pos}`) end
    end
    if slow > 60 then
        list()
        fail(`the player has been standing for a minute at {car.pos}`)
    end
    if time.now < 180 then return {} end
    local n = 0
    for _ in wrecks do
        n += 1
    end
    print(`{string.format("%.0f", way)} m, {store.round.goals} goals, {many} cars, {n} damaged`)
    if way < 900 then
        list()
        fail(`the player only got {way} m far`)
    end
    if n > 4 then fail(`{n} cars crashed`) end
    if not (seen.red and seen.yellow and seen.green) then fail("the traffic light never changed") end
    pass(`{string.format("%.0f", way)} m through the traffic`)
end
