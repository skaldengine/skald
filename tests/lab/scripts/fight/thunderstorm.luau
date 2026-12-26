local combat = require("skald/combat")
local S = require("fight/stand")
local G = {}
local WARNING, REACH = 1.1, 1.5
local BLUE = { 1.6, 3.4, 7.0, 1 }

function G.lightning(p)
    fx:bolt({ from = p + v3(rand(-5, 5), 26, rand(-5, 5)), to = p, width = 0.07, life = 0.32, jag = 2.4, light = 1.4 })
    fx:ring({ pos = p, from = 0.4, to = 5.5, width = 1.0, life = 0.5, color = { 0.8, 1.6, 3.0, 1 } })
    fx:burst({
        kind = "dust",
        pos = p + UP * 0.1,
        count = 40,
        area = v3(0.6, 0.1, 0.6),
        vel = UP * 2.4,
        spread = 2.2,
        size = 0.10,
        grow = 5,
        life = 1.4,
        drag = 2.2,
        color = { 0.80, 0.88, 1, 0.35 },
    })
    for i = 0, 3 do
        local d = dir_of(i * 90 + rand(-25, 25))
        fx:stamp({ pos = p + d * 0.7, dir = d, len = 1.1, width = 0.16, depth = 0.10, pack = 0.6 })
    end
    audio:play("stomper", { pos = p, vol = 1, pitch = 0.7, range = 60 })
    cam:shake(0.7 * clamp(1.4 - dist(p, S.hero.pos) / 12, 0.2, 1))
    S.count("lightning")
end

function G.call(p, since, victim)
    p = v3(p.x, world:ground(p.x, p.z), p.z)
    fx:ring({ pos = p, from = REACH, to = REACH, width = 0.35, life = WARNING, color = BLUE })
    local glut = fx:emitter({
        kind = "cinders",
        pos = p,
        rate = 40,
        area = v3(REACH * 0.7, 0.05, REACH * 0.7),
        vel = UP * 1.6,
        spread = 0.3,
        size = 0.008,
        life = 0.9,
        color = BLUE,
    })
    go(function()
        wait(WARNING)
        fx:stop(glut)
        if S.place ~= "fight" then return end
        G.lightning(p)
        if dist(victim.e.pos, p) < REACH then
            local act = { name = "lightning", damage = 22, poise = 30, stop = 0.08, shake = 0.8, knock = 1.3 }
            combat.damage(victim, since, act, victim.e.pos + UP, UP)
        end
    end)
end

function G.gather(s)
    local a = { snow = world.env.snowfall, wind = world.env.wind, mist = world.env.fog }
    go(function()
        tween(s, function(k)
            world.env.snowfall = lerp(a.snow, 1.3, k)
            world.env.wind = lerp(a.wind, 2.4, k)
            world.env.fog = lerp(a.mist, 0.012, k)
        end)
    end)
    audio:loop("wind", "wind", 0.7, s)
end
function G.subtract(s)
    local a = { snow = world.env.snowfall, wind = world.env.wind, mist = world.env.fog }
    go(function()
        tween(s, function(k)
            world.env.snowfall = lerp(a.snow, 0.1, k)
            world.env.wind = lerp(a.wind, 0.5, k)
            world.env.fog = lerp(a.mist, 0.004, k)
        end)
    end)
    audio:loop("wind", "wind", 0.2, s)
end

return G
