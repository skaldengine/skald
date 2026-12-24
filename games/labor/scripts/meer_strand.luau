-- Belongs to scenes/meer_strand.toml. Walk along the surf. Every minute a stronger wind gets up out at sea.
local camera = require("skald/camera")

local hero, boat = world:find("hero"), world:find("boat")
local sea = world:pool("sea")
local WALK, RUN = 1.9, 5.2

local function winds()
    while true do
        wait(60)
        sea:sea(15, 30)
        wait(60)
        sea:sea(nil, 30)
    end
end

function start()
    camera.yaw, camera.pitch, camera.dist = 12, 12, 5.0
    boat:moor(boat.pos, 5)
    go(winds)
end

function tick(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
    else
        hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
        turn(hero, yaw_to(v3(), way), 480, dt)
    end
    camera.follow(hero, nil, dt)
end
