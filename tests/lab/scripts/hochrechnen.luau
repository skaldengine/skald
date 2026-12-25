-- Belongs to scenes/hochrechnen.toml: a yard full of thin and fast things, filmed by three cameras in turn.
-- Any movement of the player ends the film and hands over the hero.
local camera = require("skald/camera")

local hero, wheel = world:find("hero"), world:find("wheel")
local brazier = world:find("brazier")
local LEFT, RIGHT, LANE, SPEED = -7.6, 7.8, 6.6, 4.6
local shot, since, way = 1, 0, 1

-- What the bot looks at
yard = { film = true, cuts = 0, turned = 0, laps = 0 }

-- Each camera: seconds, and where it is and looks at after k = 0 to 1
local shots = {
    -- Beside the runner, the fence passes in between
    {
        7.2,
        function(k)
            local x = clamp(hero.pos.x, -7, 7)
            return v3(x * 0.72 + 0.6, 1.45, 13.0), v3(x * 0.86, 1.25, 4.5), 46
        end,
    },
    -- Low over the water, the wheel mirrors in it
    {
        6,
        function(k)
            return v3(-9.7 + 1.6 * k, 1.05 + 0.1 * k, 5.4 - 0.5 * k), v3(0.6, 1.75, 0.4), 50
        end,
    },
    -- Through the grass towards the ropes
    {
        6,
        function(k)
            return v3(10.6 - 2.4 * k, 0.75 + 0.5 * k, 8.2 - 1.6 * k), v3(1.2, 1.7, 2.2), 52
        end,
    },
}

function start()
    world.fade = 1
    fx:emitter({
        kind = "funke",
        pos = brazier.pos + UP * 0.95,
        rate = 34,
        area = v3(0.16, 0.02, 0.16),
        vel = UP * 1.5,
        spread = 0.7,
        size = 0.006,
        life = 1.5,
        gravity = -0.4,
        drag = 0.8,
        wind = 0.6,
        color = { 5.0, 1.9, 0.5, 1 },
    })
    fx:emitter({
        kind = "staub",
        pos = brazier.pos + UP * 1.35,
        rate = 9,
        area = v3(0.12, 0.05, 0.12),
        vel = UP * 0.9,
        spread = 0.15,
        size = 0.13,
        grow = 5,
        life = 3.2,
        gravity = -0.1,
        drag = 0.4,
        wind = 0.7,
        color = { 0.20, 0.19, 0.18, 0.16 },
    })
end

local function run(dt)
    if hero.pos.x > RIGHT and way > 0 or hero.pos.x < LEFT and way < 0 then
        way = -way
        yard.laps += 1
    end
    hero.vel = v3(way * SPEED, 0, clamp((LANE - hero.pos.z) * 2, -1, 1))
    turn(hero, yaw_to(v3(), hero.vel), 560, dt)
end

local function film(dt)
    since += dt
    if since > shots[shot][1] then
        shot, since = shot % #shots + 1, 0
        yard.cuts += 1
        cam:cut()
    end
    cam.pos, cam.target, cam.fov = shots[shot][2](since / shots[shot][1])
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local go = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(go), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(go) * amount * (if input:down("sprint") then 5.2 else 1.9)
    turn(hero, yaw_to(v3(), go), 480, dt)
end

function tick(dt)
    -- One turn in 2.6 s, unsteady like the wind
    local w = (138 + 26 * math.sin(time.now * 0.7)) * dt
    yard.turned += w
    wheel:rotate(12, 0, yard.turned)
    if yard.film and (math.abs(input.x) + math.abs(input.y) > 0.3) then
        yard.film = false
        camera.yaw, camera.pitch, camera.dist = hero.yaw, 10, 3.6
        cam:cut()
    end
    if yard.film then
        run(dt)
        film(dt)
    else
        walk(dt)
        camera.follow(hero, nil, dt)
    end
end
