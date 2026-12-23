-- Belongs to scenes/himmel.toml: one day in a minute. A storm rises at noon, rains out, and the sun returns with
-- a rainbow. Everything here is `world.sky` and `world.weather`, see `skald docs weather`.
local camera = require("skald/camera")

local hero, hut = world:find("hero"), world:find("hut")
local WALK, RUN = 1.9, 5.2
local LAMP = hut.power
local text = { fair = "Fair", storm = "Storm", clear = "Clear", mist = "Morning mist" }

-- Which weather rises at which hour, and how many seconds it takes. One hour lasts two and a half seconds
local day = {
    { from = 2.5, name = "mist", takes = 7 },
    { from = 7.6, name = "fair", takes = 5 },
    { from = 11.0, name = "storm", takes = 6 },
    { from = 16.2, name = "fair", takes = 4 },
    { from = 20.0, name = "clear", takes = 6 },
}
local running = 0 -- number of the entry that applies now
local speed = world.sky.speed

function start()
    camera.yaw, camera.pitch, camera.dist = -4, 2, 4.2
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
    on("thunder", function(e) cam:shake(0.12 * e.volume) end)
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

-- The entry whose hour came last, before the first one it is still the last of the day before
local function entry(hour)
    local found = #day
    for i, e in day do
        if hour >= e.from then found = i end
    end
    return found
end

function tick(dt)
    walk(dt)
    camera.follow(hero, nil, dt)
    local hour = world.sky.time
    local now = entry(hour)
    if now ~= running and not store.own_weather then
        if running ~= 0 then world.weather:set(day[now].name, day[now].takes) end
        running = now
    end
    if input:pressed("use") then world.sky.speed = if world.sky.speed > 0 then 0 else speed end
    -- Someone lights the lamp in the hut at dusk
    local night = smooth((3 - world.sky.sun.y * 57) / 8)
    hut.power = damp(hut.power, LAMP * (0.04 + night), 3, dt)
    hut.glow = 0.05 + 0.95 * night
end

function draw()
    local hour = world.sky.time
    local clock = string.format("%02d:%02d", math.floor(hour), math.floor(hour % 1 * 60))
    local name = text[world.weather.state] or world.weather.state
    ui:text(28, 1000, `{clock}   {name}`, { size = 24, color = { 1, 1, 1, 0.8 }, shadow = 0.8 })
    ui:text(28, 1032, "E  Stop the time", { size = 17, color = { 1, 1, 1, 0.45 }, shadow = 0.8 })
end
