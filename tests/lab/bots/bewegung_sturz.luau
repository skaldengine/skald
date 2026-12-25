-- scene: bewegung_sturz
-- time: 150
-- Bot for `skald test`: blows that cost steps, falls in every direction, on slopes and stairs. It measures how hard the
-- head hits the ground, with and without catching the fall, and checks that the hero gets up again without a jerk.
local hero = world:find("hero")
local said = {}
local LEVEL = v3(0, 0.14, 4.5)

local function cm(x) return math.round(x * 100) end
local function tenth(x) return math.round(x * 10) / 10 end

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
-- Fall and lie still. Returns how fast the head comes down in the last NEAR metres above the ground, in m/s, and how
-- low it was before a hand was down. Then in words the hardest jerk upwards on the way: when it came, how high head
-- and chest were and which way the chest was moving. A jerk in the air is no impact, so it is only reported
local NEAR = 0.3
local function fall(what, at, way, more)
    set_up(at)
    during(0.6)
    topple(way, more)
    local last, before, hit, jerk, hand = hero:bone("head"), v3(), 0, 0, nil
    local trunk, when = hero:bone("chest"), ""
    during(2.6, function(dt, t)
        local p = hero:bone("head")
        local v = (p - last) / dt
        last = p
        local under = p.y - hero.pos.y
        local c = hero:bone("chest")
        if under < NEAR then hit = math.max(hit, -v.y) end
        if t > 0.1 and v.y - before.y > jerk then
            jerk = v.y - before.y
            local high = `head {cm(under)} cm, chest {cm(c.y - hero.pos.y)} cm at {tenth((c.y - trunk.y) / dt)} m/s`
            when = `jerk of {tenth(jerk)} m/s after {math.round(t * 100) / 100} s, {high}`
        end
        trunk = c
        before = v
        for _, h in { "hand_l", "hand_r" } do
            if not hand and hero:bone(h).y - hero.pos.y < 0.14 then hand = under end
        end
        expect(p.y > -0.1 and p.y == p.y, `{what}: the head is under the ground at {p}`)
    end)
    expect(hero.down, `{what}: not down`)
    return hit, hand or 0, when
end
local function get_up(what)
    local tries = 0
    while not hero:rise() do
        during(0.1)
        tries += 1
        expect(tries < 30, `{what}: cannot get up at {hero.pos}`)
    end
    local last, quick = hero:bone("head"), 0
    during(3.6, function(dt)
        local p = hero:bone("head")
        quick = math.max(quick, vector.magnitude(p - last) / dt)
        last = p
    end)
    expect(quick < 4.5, `{what}: the head jumps with {quick} m/s while getting up`)
    local tall = hero:bone("head").y - hero.pos.y
    expect(tall > 1.35, `{what}: the head is at {tall} m after getting up`)
    return quick
end

local function run()
    during(1)
    -- Blows: a light one costs nothing, a heavy one steps, nobody falls
    for _, ns in { 15, 120, 220 } do
        set_up(LEVEL)
        during(0.8)
        local from, slip = hero.pos, {}
        blow(ns)
        during(1.6, function() table.insert(slip, hero.slide) end)
        table.sort(slip)
        local way = dist(from, hero.pos)
        table.insert(said, `{ns} Ns: {cm(way)} cm, slip {cm(slip[#slip * 19 // 20 + 1])}`)
        expect(not hero.down, `{ns} Ns threw him over`)
        if ns == 15 then expect(way < 0.1, `{ns} Ns moved him {way} m`) end
        if ns == 220 then expect(way > 0.4 and way < 2.5, `{ns} Ns moved him {way} m`) end
    end
    for _, c in { { "forward", v3(0, 0, -1) }, { "backward", v3(0, 0, 1) }, { "sideways", v3(1, 0, 0) } } do
        local plain, _, one = fall(c[1], LEVEL, c[2], { catch = false })
        local caught, hand, two = fall(c[1], LEVEL, c[2])
        local quick = get_up(c[1])
        local head = `head comes down with {tenth(plain)} -> {tenth(caught)} m/s`
        table.insert(said, `{c[1]}: {head}, hand down at {cm(hand)} cm, up {tenth(quick)}, {two}`)
        expect(plain > 0.2, `{c[1]}: without catching the head never came down, so there is nothing to compare`)
        local worse = `{c[1]}: catching makes it worse, {plain} -> {caught} m/s`
        expect(caught <= plain * 1.1, `{worse}; without: {one}; with: {two}; hand down at {cm(hand)} cm`)
    end
    for _, c in {
        { "slope", v3(-10, 1.35, -15), v3(0, 0, 1) },
        { "stairs", v3(0, 2.2, -10.2), v3(0, 0, 1) },
        { "dead", LEVEL, v3(0.6, 0, -0.8), { limp = 0 } },
    } do
        local hit = fall(c[1], c[2], c[3], c[4])
        get_up(c[1])
        table.insert(said, `{c[1]}: {tenth(hit)} m/s`)
    end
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
