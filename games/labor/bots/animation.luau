-- scene: animation
-- time: 60
-- Bot for `skald test`: walks, runs, turns, stops, strafes in guard, strikes at two posts, rolls, falls and gets up.
-- It fails when standing feet slide, a strike misses its place, or the recordings do not follow the stick.
local hero = world:find("hero")
local posts = { world:find("post1"), world:find("post2"), world:find("post3") }
local seen, slides = {}, {}

-- Input is relative to the camera
local function toward(way, more)
    local ahead, i = vector.normalize(flat(cam.target - cam.pos)), more or {}
    i.x, i.y = vector.dot(way, vector.cross(ahead, UP)), vector.dot(way, ahead)
    return i
end
local function expect(ok, text)
    if not ok then fail(text) end
end
-- One foot always stands while walking. So the slower of the two shows how much a standing foot slides
local last = nil
local function slide(dt)
    local now = { hero:bone("toe_l"), hero:bone("toe_r") }
    if last then
        local a, b = dist(flat(now[1]), flat(last[1])) / dt, dist(flat(now[2]), flat(last[2])) / dt
        table.insert(slides, math.min(a, b))
    end
    last = now
end
-- Do the same for some time. `check` sees every frame
local function during(seconds, input, check)
    local t = 0
    while t < seconds do
        local dt = coroutine.yield(if type(input) == "function" then input() else input)
        t += dt
        if hero.motion then seen[hero.motion] = true end
        if check then check(dt, t) end
    end
end
local function until_free()
    during(0.1, {})
    local t = 0
    while store.yard.busy do
        t += coroutine.yield({})
        expect(t < 6, `still busy with {store.yard.busy}`)
    end
end

local function run()
    during(1, {})
    expect(hero.state == "free", `state {hero.state} instead of free`)
    -- Walk to and fro
    for _, way in { v3(0, 0, -1), v3(-1, 0, 0), v3(0, 0, 1) } do
        last = nil
        local from = hero.pos
        during(2.2, function() return toward(way, { walk = true }) end, function(dt, t)
            -- The turn itself may take a correcting step
            if t > 1 then slide(dt) end
        end)
        expect(dist(from, hero.pos) > 2.5, `walked only {dist(from, hero.pos)} m`)
        expect(vector.dot(vector.normalize(flat(hero.pos - from)), way) > 0.9, "walked in the wrong direction")
    end
    table.sort(slides)
    local mid, most = slides[#slides // 2], slides[#slides * 19 // 20]
    expect(mid < 0.06 and most < 0.3, `standing feet slide: {mid} m/s, {most} m/s in the worst twentieth`)
    during(1.2, {})
    -- Run, turn around, sprint, stop
    during(1.1, function() return toward(v3(1, 0, 0)) end)
    during(1.1, function() return toward(v3(-1, 0, 0)) end)
    during(1.1, function() return toward(v3(1, 0, 0), { sprint = true }) end)
    during(1.3, {})
    local bone = hero:bone("hips")
    expect(dist(flat(bone), flat(hero.pos)) < 0.3, "the figure stands away from its place")
    local n = 0
    for _ in seen do n += 1 end
    expect(n >= 6, `only {n} recordings were used`)
    -- Guard: sideways, always facing the post
    during(1.6, function() return toward(v3(1, 0, 0), { block = true }) end, function(_, t)
        if t > 0.6 then expect(hero.state == "guard", `state {hero.state} instead of guard`) end
    end)
    local near, far = nil, 99
    for _, p in posts do
        if dist(p.pos, hero.pos) < far then near, far = p, dist(p.pos, hero.pos) end
    end
    local off = math.abs((yaw_to(hero.pos, near.pos) - hero.yaw + 180) % 360 - 180)
    expect(off < 12, `turned away from the post by {off} degrees`)
    -- Three strikes in a row at each of two posts
    local worst = 0
    for _, p in { posts[1], posts[3] } do
        local t = 0
        while dist(flat(hero.pos), flat(p.pos)) > 2.6 do
            t += coroutine.yield(toward(vector.normalize(flat(p.pos - hero.pos))))
            expect(t < 6, `did not get to {p.name}`)
        end
        for _ = 1, 3 do
            local hits = store.yard.hits
            t = 0
            while store.yard.hits == hits do
                t += coroutine.yield({ attack = math.floor(t * 10) % 2 == 0 })
                expect(t < 3, `no strike at {p.name}`)
            end
            worst = math.max(worst, store.yard.miss)
        end
        until_free()
    end
    expect(worst < 0.1, `a strike ended {worst} m beside its place`)
    -- Roll, fall, get up
    local from = hero.pos
    during(0.1, toward(v3(-1, 0, 0), { dodge = true }))
    until_free()
    expect(dist(from, hero.pos) > 2, `rolled only {dist(from, hero.pos)} m`)
    during(0.1, { heavy = true })
    local low = 9
    during(1.2, {}, function() low = math.min(low, hero:bone("head").y - hero.pos.y) end)
    expect(low < 0.6, `did not fall, the head was never lower than {low} m`)
    until_free()
    during(0.6, {})
    expect(hero:bone("head").y - hero.pos.y > 1.45, "did not get up")
    pass(`{n} recordings, feet slide {math.round(mid * 1000)} mm/s, strikes {math.round(worst * 1000)} mm beside`)
end

local step = coroutine.wrap(run)
return function(dt) return step(dt) or {} end
