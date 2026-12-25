-- Belongs to scenes/spieltest.toml: walk over the old bridge and light the shrine, the bowl and the beacon.
local camera = require("skald/camera")

local hero = world:find("hero")
local WALK, RUN = 1.9, 5.0
local lights = {}
for _, name in { "shrine", "bowl", "beacon" } do
    local e = world:find(name)
    lights[name] = { e = e, power = e.power, on = 0 }
    e.power = 0
end
local near -- the one within reach

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 12, 3.6
    world.fade = 0
    tween(1, function(k) world.fade = k end)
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
    walk(dt)
    camera.follow(hero, nil, dt)
    near = nil
    for name, l in lights do
        local flicker = 0.85 + 0.15 * math.sin(time.now * 11 + #name) * math.sin(time.now * 7.3)
        l.on = damp(l.on, if store[name] then 1 else 0, 4, dt)
        l.e.power = l.power * l.on * flicker
        l.e.glow = if name == "shrine" then 0.4 + 2 * l.on else l.on
        local d = l.e.pos - hero.pos
        if not store[name] and vector.magnitude(flat(d)) < 1.6 and math.abs(d.y) < 1.2 then near = name end
    end
    if near and input:pressed("use") then
        store[near] = true
        fx:burst({
            kind = "sparks",
            pos = lights[near].e.pos + UP * 0.6,
            count = 50,
            vel = UP * 1.8,
            spread = 2.4,
            size = 0.008,
            life = 0.9,
            gravity = 2,
            color = { 6.0, 2.2, 0.5, 1 },
        })
    end
end

function draw()
    if not near then return end
    local x, y, visible = ui:project(lights[near].e.pos + UP * 1.1)
    if visible then ui:text(x, y, "E  Light", { size = 22, align = 0.5, color = { 1, 0.93, 0.8, 1 }, shadow = 0.8 }) end
end
