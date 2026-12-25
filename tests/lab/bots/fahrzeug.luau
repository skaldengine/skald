-- scene: fahrzeug
-- time: 190
-- Bot for `skald test`: six cars race over two laps. All have to get round, nobody may stay stuck, the times have to
-- be those of a fast car, and nothing may fall through the ground.
local race = require("skald/race")
local player = world:find("player")
local laps, top, off = {}, 0, 0
local still, roof, rolls = {}, {}, 0
-- The last three seconds of every car, printed when one rolls over
local way, tick = {}, 0
local function note(e, c)
    local w = way[e] or {}
    way[e] = w
    local f = "%.1f: along %.0f across %.1f y %.1f up %.2f %.0f km/h steer %.2f gas %.2f brake %.2f"
    local along, across = c.along or 0, c.across or 0
    table.insert(w, string.format(f, time.now, along, across, c.pos.y, c.up.y, c.kmh, c.steer, c.throttle, c.brake))
    if #w > 20 then table.remove(w, 1) end
end
on("crash", function(e)
    local with = if e.with then e.with.name else "?"
    if way[e.who] then table.insert(way[e.who], string.format("%.1f: crash with %s, %.1f", time.now, with, e.speed)) end
end)
on("lap", function(e)
    if e.lap > 0 then
        laps[e.who.name] = laps[e.who.name] or {}
        table.insert(laps[e.who.name], e.time)
    end
end)
return function()
    local list = race.order()
    tick += 1
    if #list < 6 then fail(`only {#list} cars`) end
    for _, p in list do
        local c = p.car.car
        top = math.max(top, c.kmh)
        if c.pos.y < -20 then fail(`{p.car.name} fell through the ground at {c.pos}`) end
        -- A driver on the roof is put back on the road after three seconds
        roof[p.car] = if c.up.y < 0.2 then (roof[p.car] or 0) + 1 / 60 else 0
        if tick % 9 == 0 then note(p.car, c) end
        if roof[p.car] == 1 / 60 then
            rolls += 1
            print(p.car.name .. " rolls over\n  " .. table.concat(way[p.car] or {}, "\n  "))
        end
        if roof[p.car] > 5 then fail(`{p.car.name} lies on its roof at {c.pos}`) end
        if rolls > 1 then fail(`cars roll over too often, last {p.car.name} at {c.pos}`) end
        if race.state == "racing" and race.clock > 5 and c.speed < 1 and not p.done then
            still[p.car] = (still[p.car] or 0) + 1 / 60
            if still[p.car] > 12 then fail(`{p.car.name} is stuck at {c.pos}, {c.along} m`) end
        else
            still[p.car] = 0
        end
    end
    if race.state ~= "finished" then
        if time.now > 175 then fail(`nobody finished: {list[1].car.name} is at {list[1].car.car.total} m`) end
        return {}
    end
    local mine = laps.player
    if not mine or #mine < 2 then fail("the player crossed the line without two laps") end
    if mine[2] > 80 or mine[2] < 55 then fail(`a lap of {mine[2]} s is not what this car can do`) end
    if top < 190 then fail(`nobody drove faster than {top} km/h`) end
    pass(string.format("laps %.2f and %.2f s, top speed %.0f km/h, %d rollovers", mine[1], mine[2], top, rolls))
end
