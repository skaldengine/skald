-- scene: fahrzeug_pass
-- time: 260
-- Bot for `skald test`: three cars drive the stage over the pass of the land. The first has to arrive, nobody may fall
-- through the ground, and the wheels have to find the surfaces of the land.
local race = require("skald/race")
local player = world:find("player")
local found, still, told, late = {}, 0, false, {}
-- The last seconds of every car, half a second apart, and who was just put back on the road
local film, since, ghosts, backs = {}, 0, {}, 0
local KEEP = 24

local function short(v, digits) return if v then string.format(`%.{digits or 1}f`, v) else "-" end
-- One line about a car: place, speed and the speed the driver wants, gear, pedals, ground under the wheels
local function line(c)
    local seen, under = {}, {}
    for _, w in c.wheels do
        local s = w.surface or "air"
        if not seen[s] then table.insert(under, s) end
        seen[s] = true
    end
    local p = c.pos
    return `{short(race.clock)} s: {short(c.along)} m, across {short(c.across)}`
        .. `, at {short(p.x)} {short(p.y)} {short(p.z)}`
        .. `, speed {short(c.speed)} of {short(c.wanted)}, gear {c.gear}, throttle {short(c.throttle, 2)}`
        .. `, brake {short(c.brake, 2)}, steer {short(c.steer, 2)}, slip {short(c.slip)}, up {short(c.up.y, 2)}`
        .. `, damage {short(c.damage, 2)}, on {table.concat(under, " ")}{if c.ghost then ", put back" else ""}`
end
local function remember()
    since += 1 / 60
    local due = since >= 0.5
    if due then since = 0 end
    for _, p in race.order() do
        local e = p.car
        local list = film[e] or {}
        film[e] = list
        if due then table.insert(list, line(e.car)) end
        if #list > KEEP then table.remove(list, 1) end
        local ghost = e.car.ghost
        if ghost and not ghosts[e] and backs < 15 then
            backs += 1
            print(`{e.name} was put back: {line(e.car)}`)
            print(`  before: {list[#list - 1] or "nothing"}`)
        end
        ghosts[e] = ghost
    end
end

-- What a car does and what is around it, for the log: this decides whether the road or the driver is to blame
local function tell(e)
    local c, w = e.car, {}
    for _, x in c.wheels do
        table.insert(w, `{x.surface or "air"} {string.format("%.2f", x.slip)}`)
    end
    local n = function(v) return if v then string.format("%.2f", v) else "none" end
    local floor = world:ground(c.pos.x, c.pos.z)
    print(`{e.name}: along {n(c.along)}, across {n(c.across)}, speed {n(c.speed)}, gear {c.gear}, rpm {n(c.rpm)}`)
    print(`  throttle {n(c.throttle)}, brake {n(c.brake)}, steer {n(c.steer)}, held {c.held}, ghost {c.ghost}`)
    print(`  damage {n(c.damage)}, upright {n(c.up.y)}, above the ground {n(c.pos.y - floor)}, airborne {c.airborne}`)
    print(`  wheels {table.concat(w, ", ")}, at {c.pos}, forward {c.forward}`)
    for name, dir in { front = c.forward, back = -c.forward, left = -c.right, right = c.right } do
        local hit = world:ray(c.pos + v3(0, 0.5, 0), dir, 8, { ignore = e, soil = false })
        if hit then
            local what = if hit.entity then hit.entity.name else hit.plant and `plant {hit.plant}` or "something fixed"
            print(`  {name}: {what} in {n(hit.dist)} m`)
        end
    end
end
local function tell_all(why)
    print(`{why}, clock {string.format("%.1f", race.clock)}`)
    for _, p in race.order() do
        tell(p.car)
        print("  the last seconds:")
        for _, l in film[p.car] or {} do
            print("    " .. l)
        end
    end
end
return function()
    remember()
    for _, p in race.order() do
        local c = p.car.car
        local floor = world:ground(c.pos.x, c.pos.z)
        -- Over the river the road is a bridge, high above the ground
        if c.pos.y < floor - 1.5 then
            tell_all("under the ground")
            fail(`{p.car.name} is under the ground at {c.pos}, {c.along} m`)
        end
        for _, w in c.wheels do
            if w.surface then found[w.surface] = true end
        end
    end
    local c = player.car
    -- Every 500 m the time, so that a slow stretch shows
    local part = (c.along or 0) // 500
    if part > 0 and not late[part] then
        late[part] = true
        print(`player at {part * 500} m after {string.format("%.1f", race.clock)} s`)
    end
    -- Backing off counts as moving. Whoever is wedged tries four times to back off and is put back on the road after
    -- about 17 s, only then something is wrong
    still = if race.state == "racing" and race.clock > 5 and math.abs(c.speed) < 1 then still + 1 / 60 else 0
    if still == 0 then told = false end
    if still > 3 and not told then
        told = true
        tell_all("the player stands")
    end
    if still > 20 then
        tell_all("the player is stuck")
        fail(`the player is stuck at {c.pos}, {c.along} m`)
    end
    if race.state ~= "finished" then
        if time.now > 250 then
            tell_all("time is up")
            fail(`nobody finished, the player is at {c.along} m`)
        end
        return {}
    end
    if not found.asphalt then fail("no wheel ever stood on the road") end
    local names = {}
    for n in found do
        table.insert(names, n)
    end
    table.sort(names)
    pass(`stage in {string.format("%.1f", c.last or 0)} s, surfaces: {table.concat(names, ", ")}`)
end
