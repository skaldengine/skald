-- The wandering stones: everything here moves at once, so that the graphics card has something to do beside drawing.
-- Rings of stones and lamps circle the altar, loose stones tumble below it, twelve wanderers walk around the circle,
-- and the camera passes the groves (zones), which load and leave without stopping anything.
local STONES, LAMPS, LOOSE, WALKERS = 120, 48, 30, 12
local ROUND = 60 -- seconds for one round of the camera

local altar, heart = world:find("altar"), world:find("heart")
local top = altar.pos.y
local LAMP = {
    { color = { 1.0, 0.42, 0.12 }, paint = { crystal = "karte_ember" } },
    { color = { 0.25, 0.75, 1.0 }, paint = {} },
    { color = { 0.35, 1.0, 0.45 }, paint = { crystal = "karte_moss" } },
}
local flying, loose, walkers = {}, {}, {}

-- Everything that circles: radius, height, speed in degrees per second, start angle, own spin
local function ring(e, r, h, speed, at, spin)
    table.insert(flying, { e = e, r = r, h = h, speed = speed, at = at, spin = spin })
end

local function place(o, t)
    local a = o.at + o.speed * t
    local lift = math.sin(math.rad(a * 3 + o.at * 7)) * 0.35
    o.e.pos = v3(math.sin(math.rad(a)) * o.r, top + o.h + lift, math.cos(math.rad(a)) * o.r)
    o.e:rotate(o.spin * t, o.spin * t * 0.6, 0)
end

for k = 1, STONES do
    local lane = k % 4
    local e = world:spawn({
        model = `rock{k % 3}`,
        scale = rand(0.22, 0.62),
        paint = { rock = "karte_stone" },
        tags = { "moving" },
    })
    local way = if lane % 2 == 0 then 1 else -1
    local r, turns = 3.6 + lane * 1.35 + rand(-0.3, 0.3), rand(8, 40)
    ring(e, r, 2.6 + lane * 0.9, way * (15 - lane * 2), k * 360 / STONES * 4, turns)
end
for k = 1, LAMPS do
    local l, lane = LAMP[k % 3 + 1], k % 3
    local e = world:spawn({
        model = "crystal",
        scale = 0.42,
        glow = 2.2,
        paint = l.paint,
        tags = { "moving" },
        light = { color = l.color, power = 7, radius = 0.1, range = 9 },
    })
    ring(e, 3.2 + lane * 3.1, 1.5 + lane * 1.0, if lane == 1 then -11 else 9, k * 360 / LAMPS * 3, 25)
end
for k = 1, LOOSE do
    local a, r = math.rad(k * 47), rand(1.6, 3.4)
    local e = world:spawn({
        model = `rock{k % 3}`,
        pos = v3(math.sin(a) * r, top + 2 + k * 0.35, math.cos(a) * r),
        scale = rand(0.14, 0.3),
        paint = { rock = "karte_stone" },
        collider = { shape = "sphere", size = { 0.55 } },
        mass = 12,
        tags = { "moving" },
    })
    table.insert(loose, e)
end
for k = 1, WALKERS do
    local a = math.rad(k * 360 / WALKERS)
    local p = v3(math.sin(a) * 7.2, 0, math.cos(a) * 7.2)
    p = v3(p.x, world:ground(p.x, p.z), p.z)
    table.insert(walkers, world:spawn({ character = "wanderer", pos = p, tags = { "moving" } }))
end

local function look(t)
    local a = math.rad(t / ROUND * 360)
    local r = 19 + 5 * math.sin(a * 2)
    local p = v3(math.sin(a) * r, 0, math.cos(a) * r)
    local target = v3(math.sin(a + 2.2) * 5, top + 2.6, math.cos(a + 2.2) * 5)
    cam.pos = v3(p.x, world:ground(p.x, p.z) + 2.6 + 1.2 * math.sin(a * 3), p.z)
    cam.target = target
end

function start()
    world.fade = 1
    look(0)
end

local kicked = 0
function tick(dt)
    local t = time.now
    for _, o in flying do
        place(o, t)
    end
    for _, e in walkers do
        local out = vector.normalize(flat(e.pos))
        -- Along the ring, and back to it if somebody was pushed away
        local way = vector.cross(UP, out) + out * (7.2 - vector.magnitude(flat(e.pos))) * 0.6
        e.vel = vector.normalize(way) * 1.5
        turn(e, yaw_to(v3(), way), 300, dt)
    end
    -- The altar throws the loose stones up again and again, back towards the middle
    if t - kicked > 2.5 then
        kicked = t
        cam:shake(0.04)
        for _, e in loose do
            local home = -flat(e.pos) * 0.45
            e:push(v3(home.x, rand(3.2, 6.0), home.z), v3(rand(-4, 4), rand(-4, 4), rand(-4, 4)))
        end
    end
    heart.glow = 1.6 + 0.5 * math.sin(t * 1.7)
    heart.power = 24 + 8 * math.sin(t * 1.7)
    heart.yaw = t * 20
    look(t)
end
