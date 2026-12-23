-- Belongs to scenes/editor.toml: the crystal turns and breathes, the wanderer walks.
local camera = require("skald/camera")

local hero, crystal = world:find("hero"), world:find("crystal")
local home = crystal.pos

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 8, 3.8
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    if vector.magnitude(way) < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * (if input:down("sprint") then 5.2 else 1.9)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    walk(dt)
    camera.follow(hero, nil, dt)
    crystal.pos = home + UP * 0.08 * math.sin(time.now * 1.4)
    crystal.yaw = time.now * 24
end
