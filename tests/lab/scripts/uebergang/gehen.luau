-- Zu Fuß mit einer Fackel, in beiden Szenen dasselbe
local camera = require("skald/camera")
local M = {}
local held = world:find("hero")
local GEHEN, RENNEN = 1.7, 4.6

function M.fackel()
    local e = world:spawn({
        name = "torch",
        model = "umlicht_fackel",
        pos = held.pos,
        fire = { pos = { 0.44, 0, 0 }, scale = 0.16, power = 5 },
    })
    e:attach(held, "hand", v3(0, 0, -0.02))
    return e
end

function M.tick(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local weg = ahead * input.y + vector.cross(ahead, UP) * input.x
    local k = math.min(vector.magnitude(weg), 1)
    if k < 0.1 then
        held.vel = v3()
    else
        held.vel = vector.normalize(weg) * k * (if input:down("sprint") then RENNEN else GEHEN)
        turn(held, yaw_to(v3(), weg), 480, dt)
    end
    camera.follow(held, nil, dt)
end

-- Kein Menü: Pause beendet das Spiel
function M.verlassen()
    if M.geht or not input:pressed("pause") then return end
    M.geht = true
    go(function()
        fade_to(0, 0.5)
        world:quit()
    end)
end

on("step", function(ev)
    if ev.who == held then audio:hit("boot", ev.on or ev.pos, clamp(0.3 + ev.force * 0.5, 0, 1), { pos = ev.pos }) end
end)

return M
