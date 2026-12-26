-- Belongs to scenes/light.toml: the hero walks with a lantern, candles float, a head light turns.
local camera = require("skald/camera")

local hero, lantern = world:find("hero"), world:find("lantern")
local beamer, disc = world:find("beamer"), world:find("disc")
local candles, grip, sway = {}, nil, 0

--- Floating candles, each one a lamp. `skald eval "candles_set(2000)"` shows what the light grid can take.
function candles_set(n)
    for _, c in candles do
        c.e:remove()
    end
    candles = {}
    for i = 1, n do
        -- Evenly spread by the golden ratio, never in a row
        local a, b, c = (i * 0.8191725) % 1, (i * 0.6710436) % 1, (i * 0.5497005) % 1
        local home = v3((a - 0.5) * 7.6, 3.1 + 4.2 * b * (1 - math.abs(a - 0.5)), -2.5 - 26.5 * c)
        local e = world:spawn({
            model = "light_candle",
            pos = home,
            rot = { i * 77 % 360, 0, 0 },
            scale = 1.25,
            glow = 1,
            rt = n < 600,
            light = {
                pos = v3(0, 0.02, 0),
                color = { 1, 0.50, 0.17 },
                power = 0.42,
                radius = 0.012,
                gap = 0.05,
                range = 5.5,
                curve = "candle",
            },
        })
        table.insert(candles, { e = e, home = home, phase = i * 1.7 })
    end
end

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 6, 3.4
    grip = world:spawn({ pos = hero.pos })
    grip:attach(hero, "hand_r", v3(0, -0.02, -0.02))
    candles_set(store.candles or 130)
end

--- The lantern hangs from the hand by its ring and swings a little with every step
local function hang(dt)
    local v = vector.magnitude(hero.vel)
    sway += (v * 7 - sway) * math.min(dt * 4, 1)
    lantern.pos = grip.pos + hero.vel * dt
    lantern:rotate(hero.yaw + 20, sway * math.sin(time.now * 5.2), sway * 0.6 * math.sin(time.now * 4.1 + 1))
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then 4.6 else 1.7)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    walk(dt)
    hang(dt)
    if hero.vel ~= v3() or input.look_x ~= 0 then store.follow = true end
    if store.follow then camera.follow(hero, nil, dt) end
    for _, c in candles do
        c.e.pos = c.home + UP * 0.06 * math.sin(time.now * 0.7 + c.phase)
    end
    beamer:rotate(-52 + 24 * math.sin(time.now * 0.23), -21 + 5 * math.sin(time.now * 0.31), 0)
    if input:pressed("use") then candles_set(if #candles < 400 then 600 else 130) end
end
