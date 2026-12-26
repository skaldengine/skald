-- Belongs to scenes/ambient.toml: E opens and closes the door, the attack button lights the torch.
local camera = require("skald/camera")

local hero, door, torch = world:find("hero"), world:find("door"), world:find("torch")
local open = 0

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 6, 3.2
    torch:attach(hero, "hand_r", v3(0, 0, -0.02))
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
    if hero.vel ~= v3() or input.look_x ~= 0 then store.follow = true end
    if store.follow then camera.follow(hero, nil, dt) end
    if input:pressed("use") then store.door = not store.door end
    if input:pressed("attack") then store.torch = not store.torch end
    -- A heavy door takes a second and a half
    open = math.clamp(open + (if store.door then dt else -dt) / 1.5, 0, 1)
    door:rotate(-105 * open * open * (3 - 2 * open), 0, 0)
    torch.power = if store.torch then 7 else 0
end
