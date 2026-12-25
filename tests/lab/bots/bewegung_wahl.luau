-- scene: bewegung_wahl
-- time: 60
-- Bot for `skald test`: does the hero take the clip that fits, and does he end up where he was told to? Dodges in eight
-- directions, blows from four sides, strikes at three distances, a dodge out of a run, and up a terrace.
local hero = world:find("hero")
local said = {}
local LEVEL = v3(0, 0.14, 4.5)
-- When the edge begins to cut
local AN = { strike1 = 0.2, strike2 = 0.15, strike3 = 0.56 }

local function cm(x) return math.round(x * 100) end
local function expect(ok, text)
    if not ok then fail(text) end
end
local function during(seconds, check)
    local t = 0
    while t < seconds do
        local dt = coroutine.yield({})
        t += dt
        if check then check(dt, t) end
    end
end
local function fresh()
    set_up(LEVEL)
    during(0.5)
end

local function dodges()
    local want = { [0] = "dodge_f", [90] = "dodge_l", [180] = "dodge_b", [270] = "dodge_l_mirrored" }
    local worst = 0
    for deg = 0, 315, 45 do
        fresh()
        local a = math.rad(deg)
        local way = v3(-math.sin(a), 0, -math.cos(a)) * 2.3
        local goal = hero.pos + way
        local secs, clip = hero:act("dodge", { way = way })
        -- Straight ahead and straight back, either side may lead
        if deg % 180 == 0 then clip = clip:gsub("_mirrored$", "") end
        if want[deg] then expect(clip == want[deg], `dodging to {deg} degrees took {clip}, not {want[deg]}`) end
        during(secs + 0.1)
        local off = dist(flat(hero.pos), flat(goal))
        worst = math.max(worst, off)
        expect(off < 0.2, `dodging to {deg} degrees with {clip} ended {cm(off)} cm away`)
    end
    table.insert(said, `dodges at most {cm(worst)} cm off`)
end
local function blows()
    local X, Z = v3(1, 0, 0), v3(0, 0, 1)
    for _, c in { { "front", Z }, { "behind", -Z }, { "left", X }, { "right", -X } } do
        for _, ns in { 30, 70 } do
            fresh()
            local what = blow(ns, c[2])
            local clip = hero.clip or "calculated"
            table.insert(said, `{c[1]} {ns} Ns: {what}, {clip}`)
            expect(what == if ns == 30 then "flinch" else "stagger", `{ns} Ns from {c[1]}: {what}`)
            if ns == 70 and c[1] == "front" then
                expect(clip:find("knocked") ~= nil, `a heavy blow from the front plays {clip}`)
            end
            -- The recording throws backwards. From behind that would be wrong
            if ns == 70 and c[1] == "behind" then
                expect(clip == "calculated", `a blow from behind plays {clip}`)
            end
            during(1.2)
            expect(not hero.down, `{ns} Ns from {c[1]} threw him over`)
        end
    end
end
local function strikes()
    for _, far in { 0.4, 1.0, 1.8 } do
        fresh()
        local goal = hero.pos + v3(0, 0, -far)
        local _, clip = hero:act("slash", { to = goal, ["until"] = "on" })
        local t0 = 0
        while hero.clip == clip and hero.clip_time < AN[clip] do
            during(0.001)
            t0 += 1
            expect(t0 < 200, `{clip} does not go on`)
        end
        local off = dist(flat(hero.pos), flat(goal))
        table.insert(said, `strike at {far} m: {clip}, {cm(off)} cm off`)
        expect(off < 0.15, `{clip} is {cm(off)} cm from its goal at {far} m when it cuts`)
        during(0.6)
    end
end
-- Out of a run into a dodge and on: how far do standing feet slide in the first moments after it?
local function on_the_run()
    fresh()
    head_for(v3(0, 0, -4))
    during(1)
    local secs = hero:act("dodge", { way = v3(0, 0, -2.5) })
    head_for(v3(-4, 0, 0))
    during(secs)
    local slip = {}
    during(0.5, function() table.insert(slip, hero.slide) end)
    table.sort(slip)
    table.insert(said, `slip after a dodge {cm(slip[#slip // 2 + 1])}, at most {cm(slip[#slip])} cm/s`)
end
local function terrace()
    set_up(v3(0, 0.14, -2.4))
    during(0.4)
    head_for(v3(0, 0, -1.7))
    local clip, miss, limb, t = nil, 0, "", 0
    while hero.pos.y < 1.1 or hero:moving() ~= "foot" do
        t += coroutine.yield({})
        expect(t < 8, `not on the terrace, {hero:moving()} at {hero.pos}`)
        if hero:moving() == "step_up" then
            clip = hero.clip or clip
            local g = hero:grips()
            if g.miss > miss then
                miss, limb = g.miss, g.limb
            end
        end
    end
    table.insert(said, `terrace: {clip}, a hold missed by {cm(miss)} cm ({limb})`)
    expect(clip == "climb_1m", `climbed the terrace with {clip}`)
    expect(miss < 0.06, `{limb} is {cm(miss)} cm off its hold`)
    head_for(v3())
    during(0.6)
    expect(hero:bone("head").y - hero.pos.y > 1.45, "does not stand upright on the terrace")
end

local function run()
    during(1)
    dodges()
    blows()
    strikes()
    on_the_run()
    terrace()
    pass(table.concat(said, "; "))
end

local thread = coroutine.create(run)
local started = false
return function(dt)
    local ok, out
    if started then ok, out = coroutine.resume(thread, dt) else ok, out = coroutine.resume(thread) end
    started = true
    if not ok then fail(out) end
    return if type(out) == "table" then out else {}
end
