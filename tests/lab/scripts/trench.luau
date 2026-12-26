-- Belongs to scenes/trench.toml: change the ground of a landscape. Mouse left digs, right piles up, F levels, E blasts.
local camera = require("skald/camera")

local hero = world:find("hero")
local WALK, RUN = 1.9, 5.6
local watch -- the camera stands still for a picture, see show()
local moved = 0 -- cubic metres in the wheelbarrow
place = nil -- a meadow without a road, found in start()

on("step", function(e)
    local under = if world:ground_kind(e.pos.x, e.pos.z) == "earth" then "gravel" else "grass"
    audio:hit("boot", under, clamp(0.3 + e.force * 0.5, 0, 1), { pos = e.pos })
end)

local function free(at)
    local low, high = 1e9, -1e9
    for k = 0, 16 do
        local r = if k > 8 then 16 else 8
        local p = at + dir_of(k * 45) * (if k == 0 then 0 else r)
        local y = world:ground(p.x, p.z)
        low, high = math.min(low, y), math.max(high, y)
        if world:ground_kind(p.x, p.z) ~= "meadow" or world:water(p.x, p.z) then return false end
        for _, n in { "pass", "lane" } do
            local _, _, away = world:spline(n):nearest(p)
            if away < 8 then return false end
        end
    end
    return high - low < 3
end
local function find()
    for far = 0, 600, 12 do
        for yaw = 0, 350, 20 do
            local at = hero.pos + dir_of(yaw) * far
            if free(at) then return v3(at.x, world:ground(at.x, at.z), at.z) end
        end
    end
    error("there is no flat meadow around the hero")
end

function start()
    if world.restored then return end
    place = find()
    hero.pos = place
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 14, 4.6
    cam:cut()
end

-- A crate that lies on the ground at `at`
function crate(at)
    return world:spawn({
        model = "physics_crate", mass = 30, tags = { "crate" },
        pos = v3(at.x, world:ground(at.x, at.z) + 0.02, at.z),
        collider = { shape = "box", size = { 0.36, 0.375, 0.36 }, offset = { 0, 0.375, 0 }, material = "wood" },
    })
end
-- Everything that can be done to the ground, side by side, for a picture and for the bot
function show()
    local mid = place
    local pit, heap = mid + v3(-10, 0, -3), mid + v3(-3.5, 0, -4)
    crate(pit)
    local out = {
        -- Straight down with steep walls, and what came out of it beside it
        pit = world:dig(pit, 2.6, 1.8, { flat = 0.7 }),
        heap = world:dig(heap, 2.6, -1.5),
        -- A place for a hut: everything within 4 m at one height
        flat = world:dig(mid + v3(4, 0, -5), 5, 4, { flat = 0.8, level = mid.y + 0.3 }),
        crater = 0,
    }
    local bang = mid + v3(11, 0, -1)
    bang = v3(bang.x, world:ground(bang.x, bang.z) + 0.3, bang.z)
    world:blast({ pos = bang, radius = 6, power = 1200, crater = 1.4 })
    out.crater = world:dug(bang)
    watch = true
    hero.pos = mid + v3(2, 0, 3)
    hero.pos = v3(hero.pos.x, world:ground(hero.pos.x, hero.pos.z), hero.pos.z)
    cam.pos, cam.target = mid + v3(1, 8.5, 14), mid + v3(0.5, 0, -2.5)
    cam:cut()
    return out
end

-- What the camera looks at, up to 9 m in front of the hero
local function aim()
    local dir = vector.normalize(cam.target - cam.pos)
    return world:ray(cam.pos + dir * dist(cam.pos, hero.pos) * 0.9, dir, 9)
end
local function work()
    local hit = aim()
    if not hit then return end
    local at = hit.pos
    if input:pressed("attack") then
        moved += world:dig(at, 0.9, 0.35, { flat = 0.3 })
    elseif input:pressed("heavy") and moved > 0.05 then
        moved += world:dig(at, 0.9, -0.3)
    elseif input:pressed("block") then
        moved += world:dig(at, 2, 0.6, { flat = 0.5, level = hero.pos.y })
    elseif input:pressed("use") then
        fx:play("grenade", { pos = at })
        world:blast({ pos = at + UP * 0.2, radius = 5, power = 900, crater = 0.9 })
    end
end
local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    if watch then
        hero.vel = v3()
        return
    end
    work()
    walk(dt)
    camera.follow(hero, nil, dt)
end

function draw()
    if store.quiet then return end
    local keys = "Mouse left  Dig      Mouse right  Pile up      F  Level      E  Blast"
    ui:text(28, 1032, keys, { size = 17, color = { 1, 1, 1, 0.5 }, shadow = 0.8 })
    local sum = string.format("%.1f m³", moved)
    ui:text(1892, 1032, sum, { size = 17, align = 1, color = { 1, 1, 1, 0.5 }, shadow = 0.8 })
end
