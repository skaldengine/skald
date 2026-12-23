-- scene: klettern
-- time: 200
-- Bot for `skald test`: the whole climbing course once. It fails when the hero is not at the height an obstacle leads
-- to, when a hand or foot slides on the rock, when the body sinks into it, or when a state it expects never comes.
local hero = world:find("hero")
local NORTH, EAST = v3(0, 0, -1), v3(1, 0, 0)
local DEEP, SLIP, MISS = 0.03, 0.02, 0.035
-- true: every part starts by itself at its own place and a failure is only printed, to see all that is wrong at once
local EACH = false
local worst = { deep = 0, slip = 0, miss = 0 }
local where = { deep = "", slip = "", miss = "" }
local stage = "start"
local bad = { deep = 0, slip = 0, miss = 0 }

local function oops(text)
    if EACH then error({ text = text }) end
    fail(text)
end
local function m() return hero:moving() end
local function landed() return m() == "foot" and hero.grounded end
-- Stick towards a direction of the world, relative to the camera
local function stick(way, extra)
    local d, ahead = vector.normalize(flat(way)), vector.normalize(flat(cam.target - cam.pos))
    local o = { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
    for k, v in extra or {} do
        o[k] = v
    end
    return o
end
local function run(way) return stick(way, { sprint = true }) end
-- Press these buttons again and again, `n` times a second
local function tap(way, n, ...)
    local o, down = {}, math.floor(time.now * n) % 2 == 0
    for _, k in { ... } do
        o[k] = down
    end
    return stick(way, o)
end
local yield = coroutine.yield
local function check_time(t0, limit, what)
    if time.now - t0 > limit then
        local p = hero.pos
        local at = string.format("%.2f %.2f %.2f", p.x, p.y, p.z)
        oops(`{stage}: {what} not reached after {limit} s, mode {m()} at {at}`)
    end
end
-- Hold this input until `done()` is true
local function until_(done, input, what, limit)
    local t0 = time.now
    while not done() do
        check_time(t0, limit or 6, what)
        yield(if type(input) == "function" then input() else input)
    end
end
local function press(action, with, frames)
    local o = table.clone(with or {})
    o[action] = true
    for _ = 1, frames or 2 do
        yield(o)
    end
    yield(with or {})
end
local function walk(x, z, how)
    how = how or {}
    local goal = v3(x, 0, z)
    local near = how.near or 0.25
    until_(function() return dist(hero.pos, goal) < near and m() == "foot" end, function()
        return stick(goal - hero.pos, { sprint = how.run })
    end, `point {x} {z}`, how.limit or 9)
end
local function rest(s)
    local t0 = time.now
    while time.now - t0 < s do
        yield({})
    end
end
local function high(y, slack)
    until_(landed, {}, "firm ground", 4)
    rest(0.3)
    if math.abs(hero.pos.y - y) > (slack or 0.14) then
        oops(`{stage}: stands at height {string.format("%.2f", hero.pos.y)}, expected {y}`)
    end
end
-- Turn the camera like a player would
local function look(way)
    way = vector.normalize(way)
    until_(function()
        return vector.dot(vector.normalize(flat(cam.target - cam.pos)), way) > 0.93
    end, function()
        local a = vector.normalize(flat(cam.target - cam.pos))
        return { look_x = if vector.dot(way, vector.cross(a, UP)) >= 0 then 0.8 else -0.8 }
    end, "the camera", 5)
end
local function is(mode) return function() return m() == mode end end

-- One obstacle after the other, `from` is where it begins
local parts = {}
local function part(name, from, f) table.insert(parts, { name = name, from = from, f = f }) end

part("vault", v3(0, 0, 24), function()
    local vaulted = false
    until_(function()
        vaulted = vaulted or m() == "vault"
        return hero.pos.z < 17.6 and m() == "foot"
    end, function() return run(NORTH) end, "the far side of the wall", 6)
    if not vaulted then oops("the wall was not vaulted") end
    high(0, 0.2)
end)
part("step up", v3(0, 0, 17.4), function()
    walk(0, 15.4)
    high(1.0)
end)
part("mantle", v3(0, 1, 15.4), function()
    walk(0, 14.9)
    until_(is("mantle"), function() return tap(NORTH, 6, "jump") end, "a mantle", 8)
    until_(is("foot"), {}, "the terrace", 4)
    high(2.0)
end)
part("jump over the river", v3(0, 2, 10.2), function()
    walk(0, 9.9)
    until_(function() return hero.pos.z < 7.75 end, function() return run(NORTH) end, "the brink", 5)
    press("jump", run(NORTH))
    until_(function() return m() == "foot" and hero.grounded and hero.pos.z < 4.0 end, function()
        return run(NORTH)
    end, "the other bank", 5)
    high(2.0)
end)
part("ledge", v3(0, 2, 3.0), function()
    walk(1.2, -0.9, { near = 0.3 })
    until_(is("hang"), function() return tap(NORTH, 5, "jump") end, "the ledge", 7)
    rest(0.4)
    local hands = hero:bone("hand_l").y
    if math.abs(hands - 4.72) > 0.16 then oops(`hands at {hands}, the ledge is at 4.7`) end
    stage = "round the corner"
    until_(function() return m() == "hang" and hero.pos.z < -5.3 end, { x = 1, y = 0 }, "the side of the block", 22)
    rest(0.3)
    stage = "up to the next ledge"
    until_(function() return m() == "foot" and hero.pos.y > 5.6 end, function()
        return { x = 0, y = 1, jump = math.floor(time.now * 2) % 2 == 0 }
    end, "the top of the block", 12)
    high(5.9)
end)
part("balance", v3(2.4, 5.9, -6.4), function()
    walk(1.2, -5.6)
    walk(-1.0, -5.6, { near = 0.2 })
    walk(-6.4, -5.6, { near = 0.3, limit = 12 })
    if math.abs(hero.pos.y - 5.97) > 0.16 then oops(`fell off the trunk, height {hero.pos.y}`) end
    walk(-9.4, -6.6)
    high(5.9)
end)
part("free climbing", v3(-9.4, 5.9, -6.6), function()
    walk(-10.0, -7.9, { near = 0.4 })
    until_(is("climb"), function() return tap(NORTH, 5, "jump") end, "the pale rock", 7)
    until_(function() return hero.pos.y > 7.6 end, { x = 0, y = 1 }, "two metres up", 9)
    local side = hero.pos.x
    until_(function() return hero.pos.x > side + 0.9 end, { x = 1, y = 0 }, "a metre to the side", 9)
    until_(function() return m() == "foot" and hero.pos.y > 11 end, { x = 0, y = 1 }, "the top of the wall", 16)
    high(11.4)
end)
part("ladder", v3(-9.6, 11.4, -10.6), function()
    walk(-7.6, -11.4)
    until_(is("ladder"), function() return tap(EAST, 5, "use", "block") end, "the ladder", 7)
    until_(is("foot"), { x = 0, y = -1 }, "its foot", 12)
    high(7.4)
end)
part("rope swing", v3(-5.2, 7.4, -11.6), function()
    walk(-5.4, -11.55)
    until_(function() return hero.pos.x > -3.15 end, function() return run(EAST) end, "the brink", 5)
    press("jump", run(EAST))
    until_(is("rope"), function() return run(EAST) end, "the rope", 3)
    -- Swing until the way forward is fast enough, then let go on the upswing
    until_(function() return hero.pos.x > 2.6 and hero.vel.x > 2.0 end, function()
        local d = if hero.vel.x >= -0.2 then 1 else -1
        return stick(v3(d, 0, 0), { sprint = true })
    end, "enough swing", 14)
    press("jump", run(EAST))
    until_(landed, function() return stick(EAST) end, "the far terrace", 5)
    high(6.6, 0.3)
end)
part("abseil", v3(8.4, 6.6, -11.0), function()
    walk(11, -9.4)
    until_(function() return m() == "rappel" or m() == "rope" end, function()
        return tap(v3(0, 0, 1), 5, "use", "block")
    end, "the rope at the edge", 8)
    until_(is("foot"), { x = 0, y = -1 }, "the bottom of the basin", 10)
    high(2.6)
end)
part("crack", v3(11, 2.6, -5.6), function()
    walk(10.8, -3.0)
    local squeezed = false
    until_(function()
        squeezed = squeezed or m() == "squeeze"
        return hero.pos.z > 3.3 and m() == "foot"
    end, function() return stick(v3((10.8 - hero.pos.x) * 2, 0, 1)) end, "the other side of the crack", 14)
    if not squeezed then oops("the hero walked through the crack without squeezing") end
end)
part("slide", v3(10.8, 2.6, 3.3), function()
    local slid = false
    until_(function()
        slid = slid or hero.sliding
        return m() == "swim" or m() == "dive"
    end, function() return stick(v3((11 - hero.pos.x), 0, 1)) end, "the water", 9)
end)
part("swim", v3(12, -1.4, 8.5), function()
    until_(function() return m() == "swim" and hero.pos.z > 13.6 and math.abs(hero.pos.x - 14.5) < 0.5 end, function()
        return stick(v3(14.5, 0, 14) - hero.pos, { sprint = true })
    end, "the gate", 14)
    stage = "dive"
    until_(function() return m() == "dive" and hero.pos.y < -3.6 end, { dodge = true }, "the depth of the gate", 8)
    until_(function() return hero.pos.z > 19.2 end, function()
        return stick(v3(14.5, 0, 24) - hero.pos, { dodge = hero.pos.y > -3.2, jump = hero.pos.y < -4.0 })
    end, "the far side of the gate", 12)
    until_(is("swim"), { jump = true }, "the surface", 8)
    if hero.wet < 0.9 then oops(`only {hero.wet} wet after diving`) end
    stage = "out at the bank"
    until_(function() return m() == "foot" and hero.grounded and hero.pos.y > -0.2 end, function()
        return tap(v3(14, 0, 27) - hero.pos, 3, "jump")
    end, "dry land", 14)
    high(0, 0.2)
end)
part("grappling hook", v3(14.4, 0, 26.0), function()
    walk(12.6, 29.6, { limit = 14 })
    high(1.9)
    walk(11.4, 29.2, { near = 0.3 })
    look(v3(-1, 0, 0))
    until_(is("rope"), function()
        return tap(-EAST, 4, "use", "block")
    end, "the hook", 5)
    until_(function() return hero.pos.x < 5.2 and hero.vel.x < -1.5 end, function()
        local d = if hero.vel.x <= 0.2 then -1 else 1
        return stick(v3(d, 0, 0), { sprint = true })
    end, "enough swing", 14)
    press("jump", run(-EAST))
    until_(landed, function() return stick(-EAST) end, "the meadow", 5)
end)
part("back", v3(3, 0, 27), function()
    walk(1, 26, { run = true })
end)

local function report()
    local t = {}
    for _, k in { "deep", "slip", "miss" } do
        table.insert(t, `{k} {string.format("%.1f", worst[k] * 100)} cm ({where[k]})`)
    end
    return table.concat(t, ", ")
end
local function course()
    rest(1.0)
    for _, p in parts do
        stage = p.name
        if EACH then
            hero:release()
            hero:teleport(p.from, 0)
            rest(0.7)
            worst = { deep = 0, slip = 0, miss = 0 }
        end
        local t0 = time.now
        if EACH then
            local ok, e = pcall(p.f)
            print(`{if ok then "ok  " else "BAD "} {p.name}: {string.format("%.1f", time.now - t0)} s, {report()}`)
            if not ok then print(`     {if type(e) == "table" then e.text else e}`) end
        else
            p.f()
        end
    end
    pass(`whole course in {math.floor(time.now)} s, {report()}`)
end

local play = coroutine.create(course)
return function()
    local g = hero:grips()
    for k, most in { deep = DEEP, slip = SLIP, miss = MISS } do
        local limb = if k == "deep" then g.part else g.limb
        if g[k] > worst[k] then
            worst[k], where[k] = g[k], `{limb} in {m()}`
        end
        -- One frame may lie, for example while a pose changes. Three in a row do not.
        bad[k] = if g[k] > most then bad[k] + 1 else 0
        if bad[k] > 3 and not EACH then
            local cm = string.format("%.1f", g[k] * 100)
            fail(`{stage}: {k} {cm} cm at {limb}, mode {m()}, allowed are {most * 100} cm`)
        end
    end
    local ok, out = coroutine.resume(play)
    if not ok then error(out) end
    return out or {}
end
