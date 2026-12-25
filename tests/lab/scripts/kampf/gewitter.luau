-- Das Gewitter der zweiten Hälfte: ein Kreis am Boden warnt, dann schlägt es dort ein
local combat = require("skald/combat")
local S = require("kampf/stand")
local G = {}
local WARNUNG, WEITE = 1.1, 1.5
local BLAU = { 1.6, 3.4, 7.0, 1 }

function G.blitz(p)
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
    -- Vier Risse im Schnee, vom Einschlag nach außen
    for i = 0, 3 do
        local d = dir_of(i * 90 + rand(-25, 25))
        fx:stamp({ pos = p + d * 0.7, dir = d, len = 1.1, width = 0.16, depth = 0.10, pack = 0.6 })
    end
    audio:play("stampfer", { pos = p, vol = 1, pitch = 0.7, range = 60 })
    cam:shake(0.7 * clamp(1.4 - dist(p, S.held.pos) / 12, 0.2, 1))
    S.zaehl("blitz")
end

-- Einschlag an `p`, wer im Kreis steht, wird getroffen. `von` ist der Kämpfer, der ihn gerufen hat
function G.ruf(p, von, opfer)
    p = v3(p.x, world:ground(p.x, p.z), p.z)
    fx:ring({ pos = p, from = WEITE, to = WEITE, width = 0.35, life = WARNUNG, color = BLAU })
    local glut = fx:emitter({
        kind = "cinders",
        pos = p,
        rate = 40,
        area = v3(WEITE * 0.7, 0.05, WEITE * 0.7),
        vel = UP * 1.6,
        spread = 0.3,
        size = 0.008,
        life = 0.9,
        color = BLAU,
    })
    go(function()
        wait(WARNUNG)
        fx:stop(glut)
        if S.ort ~= "kampf" then return end
        G.blitz(p)
        if dist(opfer.e.pos, p) < WEITE then
            local act = { name = "blitz", damage = 22, poise = 30, stop = 0.08, shake = 0.8, knock = 1.3 }
            combat.damage(opfer, von, act, opfer.e.pos + UP, UP)
        end
    end)
end

function G.aufziehen(s)
    local a = { schnee = world.env.snowfall, wind = world.env.wind, nebel = world.env.fog }
    go(function()
        tween(s, function(k)
            world.env.snowfall = lerp(a.schnee, 1.3, k)
            world.env.wind = lerp(a.wind, 2.4, k)
            world.env.fog = lerp(a.nebel, 0.012, k)
        end)
    end)
    audio:loop("wind", "wind", 0.7, s)
end
function G.abziehen(s)
    local a = { schnee = world.env.snowfall, wind = world.env.wind, nebel = world.env.fog }
    go(function()
        tween(s, function(k)
            world.env.snowfall = lerp(a.schnee, 0.1, k)
            world.env.wind = lerp(a.wind, 0.5, k)
            world.env.fog = lerp(a.nebel, 0.004, k)
        end)
    end)
    audio:loop("wind", "wind", 0.2, s)
end

return G
