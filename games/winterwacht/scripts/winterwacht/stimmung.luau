-- Winterwacht, Stimmung: Licht und Wetter, Runen, Farbe der Feuer, aufgewirbelter Schnee.
local G = require("winterwacht/stand")
local bann = G.bann
local S = {}

function S.env_to(goal, secs)
    local from = {}
    for k in goal do
        from[k] = world.env[k]
    end
    go(function()
        tween(secs, function(q)
            for k, v in goal do
                local a = from[k]
                world.env[k] = if type(v) == "table"
                    then { lerp(a[1], v[1], q), lerp(a[2], v[2], q), lerp(a[3], v[3], q) }
                    else lerp(a, v, q)
            end
        end)
    end)
end

function S.glow_to(e, v, secs)
    go(function()
        local a = e.glow
        tween(secs, function(q)
            if e.alive then e.glow = lerp(a, v, q) end
        end)
    end)
end

function S.runen(v, secs)
    S.glow_to(bann, v, secs)
    for _, m in world:all("rune") do
        S.glow_to(m, v * 0.4, secs)
    end
end

function S.feuer_farbe(tint, power)
    for i, s in world:all("schale") do
        go(function()
            wait(i * 0.12)
            local a = s.fire
            tween(0.35, function(q) s.fire = lerp(a, 0.4, q) end)
            s.fire_tint = tint
            fx:burst({
                kind = "cinders",
                pos = s.pos + UP * 1.4,
                count = 60,
                vel = UP * 3,
                spread = 1.6,
                size = 0.012,
                life = 1.6,
                color = { tint.x * 3, tint.y * 3, tint.z * 3, 1 },
            })
            tween(0.8, function(q) s.fire = lerp(0.4, power, q) end)
        end)
    end
end

function S.schnee_stoss(pos, n, kraft)
    fx:burst({
        kind = "dust",
        pos = pos + UP * 0.1,
        count = n,
        area = v3(0.6, 0.05, 0.6),
        vel = UP * 1.6 * kraft,
        spread = 2.4 * kraft,
        size = 0.16,
        grow = 4,
        life = 1.5,
        gravity = 1.6,
        drag = 2.2,
        color = { 0.80, 0.88, 1.0, 0.34 },
    })
    fx:burst({
        kind = "chunks",
        pos = pos + UP * 0.1,
        count = math.floor(n * 0.5),
        vel = UP * 3.4 * kraft,
        spread = 2.6 * kraft,
        size = 0.022,
        life = 1.4,
        gravity = 9.8,
        color = { 0.85, 0.92, 1.0, 1 },
    })
end

return S
