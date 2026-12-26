-- Lab: one scene out of many files. The houses and lanterns are prefabs, the forest is rows of a [[place]].
-- This script adds a cart, also a prefab: everything on it follows, its light too.
local camera = require("skald/camera")

local hero = world:find("hero")
local WALK, RUN = 1.9, 5.2
local PULL = 2.55 -- from the axle of the cart to the hands on its shafts
local STOPS = { v3(1.6, 0, 9), v3(0.6, 0, -4), v3(-1.6, 0, -14), v3(1.2, 0, -22), v3(2.6, 0, -12), v3(2.2, 0, 2) }

local carter = world:spawn({ name = "carter", character = "wanderer", pos = STOPS[1], ground = true })
local cart = world:spawn({ prefab = "scenery_cart", name = "cart", pos = STOPS[1] + v3(0, 0, PULL), ground = true })
local stop = 2

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 9, 4.4
    carter.yaw = yaw_to(STOPS[1], STOPS[2])
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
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

-- The carter walks from stop to stop, the axle stays behind the hands and draws the curves of a real cart
local function pull(dt)
    if dist(flat(carter.pos), STOPS[stop]) < 1.2 then stop = stop % #STOPS + 1 end
    turn(carter, yaw_to(flat(carter.pos), STOPS[stop]), 35, dt)
    carter.vel = carter.forward * 1.15
    local axle = flat(carter.pos) + vector.normalize(flat(cart.pos) - flat(carter.pos)) * PULL
    cart.pos = v3(axle.x, world:ground(axle.x, axle.z), axle.z)
    cart.yaw = yaw_to(axle, flat(carter.pos))
end

function tick(dt)
    walk(dt)
    pull(dt)
    camera.follow(hero, nil, dt)
end
