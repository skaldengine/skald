-- Belongs to scenes/glass_drive.toml: drives the car down the street, turns wheel and wipers, keeps a car in front.
local car, screen, wheel = world:find("car"), world:find("windscreen"), world:find("wheel")
local ahead = world:find("ahead")
local wipers = { world:find("wiper0"), world:find("wiper1") }
local SPEED, HOME, AWAY = 11, 0, -350 -- m/s; where the street begins and where the drive starts again
local PIVOT = { v3(-0.02, 0.905, -1.035), v3(0.60, 0.905, -1.03) }
local EYE = v3(-0.36, 1.21, 0.30)
local since = 0

-- Blades lie to the left of their pivots and swing up over the glass
local function sweep(angle)
    for k, blade in wipers do
        blade:attach(car, nil, PIVOT[k], v3(180, -56.8, angle))
    end
end

function start()
    screen:attach(car)
    wheel:attach(car, nil, v3(-0.36, 0.86, -0.27), v3(0, -24, 0))
    for k, x in { -0.62, 0.62 } do
        world:find(`beam{k - 1}`):attach(car, nil, v3(x, 0.66, -2.05))
        world:find(`tail{k - 1}`):attach(ahead, nil, v3(x * 0.9, 0.70, 0.12))
    end
    sweep(0)
    wait(0)
    for _, blade in wipers do
        blade:wiper(screen, { reach = { 0.095, 0.565 }, swing = { 0, 104 } })
    end
end

function tick(dt)
    since += dt
    local z = car.pos.z - SPEED * dt
    local jump = z < AWAY
    if jump then z = HOME end
    local sway = 0.10 * math.sin(time.now * 0.37)
    car.pos = v3(1.8 + sway, 0.07 + 0.003 * math.sin(time.now * 9.1), z)
    ahead.pos = v3(1.8 + 0.12 * math.sin(time.now * 0.31 + 1), 0.07, z - 13 + 2 * math.sin(time.now * 0.21))
    wheel:attach(car, nil, v3(-0.36, 0.86, -0.27), v3(0, -24, -22 * math.cos(time.now * 0.37)))
    -- One stroke up and down in 1.3 s, then a short rest
    local t = math.min(since % 1.7, 1.3) / 1.3
    sweep(52 - 52 * math.cos(t * 2 * math.pi))
    cam.pos = car.pos + EYE
    cam.target = car.pos + EYE + v3(0.12, -0.10, -4)
    if jump then cam:cut() end
end
