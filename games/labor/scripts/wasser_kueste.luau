-- Belongs to scenes/wasser_kueste.toml. Walk along the surf. The storm swells and calms down every two minutes.
local camera = require("skald/camera")

local hero, boat = world:find("hero"), world:find("boat")
local sea = world:pool("sea")
local WALK, RUN = 1.9, 5.2

function start()
    camera.yaw, camera.pitch, camera.dist = 12, 12, 5.0
    boat:moor(boat.pos, 5)
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    -- Water slows down whoever wades, and its current carries them along
    local w = world:water(hero.pos.x, hero.pos.z, hero.pos.y)
    local deep = if w then clamp(w.y - hero.pos.y, 0, 1.4) else 0
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK) * (1 - 0.45 * deep)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    walk(dt)
    camera.follow(hero, nil, dt)
    if math.floor(time.now) % 60 == 0 then sea:swell(if math.floor(time.now / 60) % 2 == 0 then 1 else 0.6, 20) end
end
