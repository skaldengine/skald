-- The clock of stones: work for the processor that is the same in every run.
-- Walkers cost animation and collision, loose stones cost physics, the ring of minutes and the watches cost scripts.
local crowd = require("skald/crowd")

local LANES = { { r = 7.4, n = 12, dir = 1 }, { r = 10.6, n = 16, dir = -1 }, { r = 14.0, n = 20, dir = 1 } }
local LOOSE, MINUTES = 200, 60
crowd.linse = 0

local function around(a, r) return v3(math.sin(math.rad(a)) * r, 0, -math.cos(math.rad(a)) * r) end
local function on_ground(p, up) return v3(p.x, world:ground(p.x, p.z) + (up or 0), p.z) end

-- Three rings of walkers, neighbours go in opposite directions
crowd.list = {}
for _, lane in LANES do
    local points = {}
    for k = 1, 12 do
        points[k] = around(k * 30, lane.r)
    end
    for k = 1, lane.n do
        local e = world:spawn({
            character = "wanderer",
            pos = on_ground(around(k * 360 / lane.n, lane.r)),
            tags = { "walker" },
        })
        crowd.walk(e, {
            punkte = points,
            ring = true,
            dir = lane.dir,
            start = (k - 0.5) / lane.n,
            speed = rand(1.0, 1.6),
        })
    end
end

-- Loose stones fall into the bowl
local loose = {}
for k = 1, LOOSE do
    local r, s = 0.4 + 2.2 * ((k * 0.618) % 1), rand(0.2, 0.42)
    local e = world:spawn({
        model = `rock{k % 3}`,
        pos = on_ground(around(k * 137.5, r), 1.5 + k * 0.045),
        rot = { rand(0, 360), rand(0, 360), 0 },
        scale = s,
        paint = { rock = "takt_stone" },
        collider = { shape = "sphere", size = { 0.55 * s } },
        mass = 90 * s,
        tags = { "loose" },
    })
    loose[k] = e
end

-- Sixty stones, one for every second of a minute. Each knows its place and hops when its second comes
local minutes = {}
for k = 1, MINUTES do
    local home = on_ground(around(k * 6, 5.7), 0.05)
    local five = k % 5 == 0
    minutes[k] = {
        home = home,
        e = world:spawn({
            model = if five then "crystal" else `rock{k % 3}`,
            pos = home,
            rot = { 0, k * 47, 0 },
            scale = if five then 0.5 else 0.3,
            glow = if five then 1.6 else 0,
            paint = if five then { crystal = "takt_light" } else { rock = "takt_stone" },
            light = if five then { color = { 1, 0.55, 0.2 }, power = 5, radius = 0.1, range = 6 } else nil,
            tags = { "minute" },
        }),
    }
end

local second = 0
local function beat()
    second += 1
    local m = minutes[(second - 1) % MINUTES + 1]
    fx:burst({
        kind = "staub",
        pos = m.home,
        count = 14,
        vel = UP * 0.7,
        spread = 1.2,
        size = 0.18,
        grow = 2.4,
        life = 1.4,
        drag = 2,
        color = { 0.30, 0.26, 0.21, 0.3 },
    })
    -- Every fifth second the bowl is stirred, otherwise the stones would fall asleep
    if second % 5 == 0 then
        for k, e in loose do
            if k % 4 == second // 5 % 4 then
                local p = flat(e.pos)
                e:push(UP * 4.2 - p * 0.35, v3(p.z, 1, -p.x))
            end
        end
    end
end

local last = -1
function tick(dt)
    crowd.update(dt)
    local s = math.floor(time.now)
    if s ~= last then
        last = s
        beat()
    end
    -- The stone of this second jumps, the ones before it still settle
    for back = 0, 3 do
        local k = (second - 1 - back) % MINUTES + 1
        local t = time.now - s + back
        local h = math.max(0, 1.1 * math.sin(math.min(t * 1.6, 1) * math.pi)) * (if back == 0 then 1 else 0)
        minutes[k].e.pos = minutes[k].home + UP * h
    end
end
