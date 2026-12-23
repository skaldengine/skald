-- Belongs to scenes/geometrie.toml: a walk along a dry creek through a valley with a million plants and rocks.
local camera = require("skald/camera")

local hero = world:find("hero")
local WALK, RUN = 1.9, 5.2

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 8, 3.6
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

local function walk(dt)
    -- Input is relative to the camera: y = forward, x = right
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
end
