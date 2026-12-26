-- Belongs to scenes/physics.toml: a yard to demolish. Walk, throw stones, light a fuse, and fire the catapult.
-- What the engine does by itself: breaking, falling, sounds and dust (breakables/, impacts.toml), wind in the cloth.
local camera = require("skald/camera")

local hero = world:find("hero")
local arm, axle = world:find("arm"), world:joint("axle")
local spoon = v3(0, 0.27, 2.26) -- where the ball lies, in the axes of the arm
local RUN, WALK = 5.2, 1.9
local loaded, winding = nil, 0
local seat -- holds the ball in the spoon until the arm stands steep
local thrown, broken, flown = 0, 0, 0
local used = {} -- balls that have already been in the spoon
local hint = 0
film = false -- a script outside may take the camera

-- A point in the axes of a thing, in the world
local function spot(e, p)
    return e.pos + e.right * p.x + e.up * p.y - e.forward * p.z
end

-- ---------------- Catapult
local function lay(b)
    loaded, used[b.id] = b, true
    b.pos = spot(arm, spoon)
    b.speed = v3()
    seat = world:joint({ kind = "fixed", a = b, b = arm })
end
local function load_ball()
    for _, b in world:all("ball") do
        if not used[b.id] then return lay(b) end
    end
    -- Out of stones: the quarry never is
    lay(world:spawn({
        model = "physics_ball",
        pos = spot(arm, spoon),
        body = { mass = 70, fast = true },
        tags = { "ball" },
        collider = { shape = "sphere", size = { 0.2 }, material = "stone" },
    }))
end
function fire(power)
    if not loaded then return false end
    axle:drive({ target = -62, stiffness = 10200 * (power or 1), damping = 60 })
    audio:play("physics_toss", { pos = arm.pos, vol = 1 })
    cam:shake(0.25)
    loaded, winding, thrown = nil, 2.2, thrown + 1
    return true
end
local function rewind_arm(dt)
    if seat and not loaded and axle.at < -50 then
        seat:remove()
        seat = nil
    end
    if winding <= 0 then return end
    winding = winding - dt
    if winding < 1.4 then axle:drive({ target = 6, stiffness = 1500, damping = 900 }) end
    if winding <= 0 then
        axle:drive({ target = 6, stiffness = 4000, damping = 300 })
        load_ball()
    end
end

-- ---------------- The hand of the hero: a stone, a push, a powder keg
local function throw()
    local dir = vector.normalize(cam.target - cam.pos)
    local b = world:spawn({
        model = "physics_ball",
        pos = hero.pos + UP * 1.55 + dir * 0.7,
        scale = 0.42,
        body = { mass = 6, fast = true },
        collider = { shape = "sphere", size = { 0.2 }, material = "stone" },
    })
    b.speed = dir * 24 + UP * 2.2
    b.spin = v3(rand(-9, 9), rand(-9, 9), 0)
    go(function()
        wait(20)
        b:remove()
    end)
end
function blow_up(pos, power)
    world:blast({ pos = pos, radius = 6.5, power = power or 2600, lift = 0.5 })
    audio:play("physics_bang", { pos = pos, vol = 1, range = 160 })
    cam:shake(0.9)
    fx:burst({
        kind = "flames",
        pos = pos,
        count = 60,
        spread = 5,
        size = 0.5,
        grow = 2.2,
        life = 0.5,
        drag = 4,
        color = { 6, 2.4, 0.7, 0.9 },
    })
    fx:burst({
        kind = "sparks",
        pos = pos,
        count = 160,
        spread = 11,
        vel = UP * 4,
        size = 0.012,
        life = 1.4,
        gravity = 9,
        color = { 7, 3, 0.8, 1 },
    })
    fx:burst({
        kind = "dust",
        pos = pos,
        count = 70,
        spread = 5,
        vel = UP * 1.5,
        size = 0.5,
        grow = 5,
        life = 5,
        drag = 2.4,
        color = { 0.34, 0.30, 0.26, 0.4 },
        wind = 0.8,
    })
end

-- ---------------- Shields: strapped to the forearm until the one who bears it falls
local BOARD = { shape = "box", size = { 0.4, 0.4, 0.03 }, offset = { 0, 0, -0.05 }, material = "wood" }
local shields = {}
local function arm_soldiers()
    for i, s in world:all("soldier") do
        if i % 2 == 1 then
            local b = world:spawn({ model = "physics_shield", pos = s.pos, tags = { "shield" }, breaks = true })
            b:attach(s, "fore_l", v3(-0.07, -0.09, -0.06), v3(62, 0, -30))
            shields[s.id] = b
        end
    end
end

-- ---------------- What the yard reports
story = {} -- what broke, for the bot
on("break", function(e)
    table.insert(story, `{e.who.model} at {e.pos} after {time.now} s, {e.area} m2`)
    broken = broken + e.area
    if e.area > 0.8 then cam:shake(math.min(0.12 + e.area * 0.05, 0.6) * smooth((22 - dist(e.pos, cam.pos)) / 18)) end
end)
on("snap", function(e) audio:play("physics_rope", { pos = e.pos, vol = 0.8 }) end)
on("rip", function(e) audio:play("physics_crack", { pos = e.pos, vol = 0.5 }) end)
on("fall", function(e)
    flown = flown + 1
    local b = shields[e.who.id]
    if b and not b.broken then b:loosen(BOARD, 5) end
    shields[e.who.id] = nil
end)

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 9, 3.8
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
    load_ball()
    arm_soldiers()
end

local function walk(dt)
    if hero.down then return end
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
    rewind_arm(dt)
    walk(dt)
    if input:pressed("attack") then throw() end
    if input:pressed("heavy") then blow_up(hero.pos + hero.forward * 5 + UP * 0.6) end
    local near = dist(hero.pos, arm.pos) < 3.4
    hint = damp(hint, if near and loaded then 1 else 0, 8, dt)
    if near and input:pressed("use") then fire() end
    if not film then camera.follow(hero, nil, dt) end
end

function draw()
    if hint > 0.02 then
        local look = { size = 24, align = 0.5, color = { 0.98, 0.92, 0.8, hint }, shadow = 0.8 }
        ui:text(ui.width * 0.5, 930, "E  Fire the catapult", look)
    end
end
