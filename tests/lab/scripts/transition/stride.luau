local camera = require("skald/camera")
local M = {}
local hero = world:find("hero")
local STRIDE, RACE = 1.7, 4.6

function M.torch()
    local e = world:spawn({
        name = "torch",
        model = "ambient_torch",
        pos = hero.pos,
        fire = { pos = { 0.44, 0, 0 }, scale = 0.16, power = 5 },
    })
    e:attach(hero, "hand", v3(0, 0, -0.02))
    return e
end

function M.tick(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local k = math.min(vector.magnitude(way), 1)
    if k < 0.1 then
        hero.vel = v3()
    else
        hero.vel = vector.normalize(way) * k * (if input:down("sprint") then RACE else STRIDE)
        turn(hero, yaw_to(v3(), way), 480, dt)
    end
    camera.follow(hero, nil, dt)
end

function M.abandoned()
    if M.walks or not input:pressed("pause") then return end
    M.walks = true
    go(function()
        fade_to(0, 0.5)
        world:quit()
    end)
end

on("step", function(ev)
    if ev.who == hero then audio:hit("boot", ev.on or ev.pos, clamp(0.3 + ev.force * 0.5, 0, 1), { pos = ev.pos }) end
end)

return M
