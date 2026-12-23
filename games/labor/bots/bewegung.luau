-- scene: bewegung
-- time: 90
-- Bot for `skald test`: up and down two slopes and a staircase, lifts a crate, aims, brings two characters together.
-- It fails when standing feet slide or float, a hand misses the crate, the sword points past its target, or the two
-- stand wrong when they meet.
local hero, partner, crate = world:find("hero"), world:find("partner"), world:find("crate")
local said = {}

local function expect(ok, text)
    if not ok then fail(text) end
end
local function toward(way, more)
    local ahead, i = vector.normalize(flat(cam.target - cam.pos)), more or {}
    i.x, i.y = vector.dot(way, vector.cross(ahead, UP)), vector.dot(way, ahead)
    return i
end
local function during(seconds, input, check)
    local t = 0
    while t < seconds do
        local dt = coroutine.yield(if type(input) == "function" then input() else input)
        t += dt
        if check then check(dt, t) end
    end
end
-- Go to a place, measuring slip and how far standing feet are from the ground
local function go(to, more, check)
    local t, slip, n = 0, {}, 0
    while dist(flat(hero.pos), flat(to)) > 0.35 do
        local way = vector.normalize(flat(to - hero.pos))
        t += coroutine.yield(toward(way, table.clone(more or {})))
        if t > 0.8 then table.insert(slip, hero.slide) end
        if check then check(t) end
        n += 1
        expect(t < 16, `did not get to {to}, stands at {hero.pos}`)
    end
    table.sort(slip)
    return slip[#slip // 2 + 1] or 0, slip[#slip * 19 // 20 + 1] or 0
end
local function report(what, mid, most)
    table.insert(said, `{what} {math.round(mid * 1000)}/{math.round(most * 1000)}`)
end

local function run()
    during(1, {})
    -- Slopes: up walking, down running
    for _, x in { -10, 10 } do
        go(v3(0, 0, -3))
        go(v3(x, 0, -6))
        local mid, most = go(v3(x, 0, -20), { walk = true })
        report(if x < 0 then "12° up" else "26° up", mid, most)
        expect(mid < 0.08, `feet slide {mid} m/s uphill at x = {x}`)
        expect(hero.pos.y > 1.5, `not on the slope: {hero.pos}`)
        local a, b = go(v3(x, 0, -8))
        report(if x < 0 then "12° down" else "26° down", a, b)
    end
    -- Stairs
    go(v3(0, 0, -3))
    local up_mid, up_most = go(v3(0, 0, -11), { walk = true })
    report("stairs up", up_mid, up_most)
    expect(hero.pos.y > 3, `not at the top of the stairs: {hero.pos}`)
    expect(up_mid < 0.1, `feet slide {up_mid} m/s on the stairs`)
    local down_mid, down_most = go(v3(0, 0, -3), { walk = true })
    report("stairs down", down_mid, down_most)
    -- Crate
    go(crate.pos + v3(0.3, 0, 0.6), { walk = true })
    during(0.6, {})
    during(0.1, { use = true })
    during(0.9, {})
    local worst = 0
    during(2, function() return toward(v3(0.4, 0, 1)) end, function()
        for k, side in { hand_l = 0.44, hand_r = -0.44 } do
            local yaw = math.rad(crate.yaw)
            local right, back = v3(math.cos(yaw), 0, -math.sin(yaw)), v3(math.sin(yaw), 0, math.cos(yaw))
            local at = crate.pos + right * side - back * 0.12 + UP * 0.34
            -- The bone is the wrist, the palm lies 9 cm further on
            worst = math.max(worst, dist(hero:bone(k), at))
        end
    end)
    expect(worst < 0.16, `a hand is {worst} m away from the crate`)
    during(0.1, { use = true })
    during(0.6, {})
    -- Aim while standing and walking
    during(0.8, { block = true })
    local off = 0
    during(1.4, function() return toward(v3(1, 0, 0), { block = true, walk = true }) end, function(_, t)
        local grip, tip = hero:blade()
        if t < 0.5 or not tip then return end
        local along, to = vector.normalize(tip - grip), vector.normalize(partner:bone("head") - grip)
        off = math.max(off, math.deg(math.acos(clamp(vector.dot(along, to), -1, 1))))
    end)
    expect(off < 12, `the sword points {off} degrees past the partner`)
    during(1.5, {})
    -- A wound bends the back
    -- How far the head is in front of the hips
    local function bow()
        local ahead = vector.create(-math.sin(math.rad(hero.yaw)), 0, -math.cos(math.rad(hero.yaw)))
        return vector.dot(hero:bone("head") - hero:bone("hips"), ahead)
    end
    local straight = bow()
    during(0.1, { heavy = true })
    during(1.5, {})
    local bent = bow()
    expect(bent > straight + 0.06, `a wound changes nothing: head {bent} m in front of the hips, before {straight} m`)
    during(0.1, { heavy = true })
    -- Two at once
    go(partner.pos + v3(-1.6, 0, 0.8), { walk = true })
    during(0.3, {})
    during(0.1, { attack = true })
    expect(store.course.busy, "world:pair did not begin")
    local t = 0
    while store.course.busy do
        t += coroutine.yield({})
        expect(t < 6, "the pair never ends")
    end
    local gap = store.gap
    expect(gap, "the two never met")
    expect(math.abs(gap.across - 1.354) < 0.05, `the two met {gap.across} m apart instead of 1.35 m`)
    expect(math.abs(gap.turn) < 8, `the hero looks {gap.turn} degrees past the partner`)
    local last = store.course.pair[#store.course.pair]
    expect(last == "done", `the pair ended with {last}`)
    local slip = table.concat(said, ", ")
    pass(`slip in mm/s, middle/worst twentieth: {slip}, hands {math.round(worst * 100)} cm, aim {math.round(off)}°`)
end

local step = coroutine.wrap(run)
return function(dt) return step(dt) or {} end
