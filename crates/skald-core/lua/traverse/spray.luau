-- Wasser und Staub an kletternden und schwimmenden Figuren, Teil von skald/traverse.
local S = {}

function S.drops(p, n, up, wide, size)
    fx:burst({
        kind = "gischt",
        pos = p,
        count = n,
        vel = UP * up,
        spread = wide,
        size = size,
        grow = 0.7,
        life = 0.7,
        gravity = 9,
        area = { 0.25, 0.02, 0.25 },
        color = { 0.85, 0.93, 1, 0.8 },
    })
end

function S.dust(p, n)
    fx:burst({
        kind = "staub",
        pos = p,
        count = n,
        vel = v3(0, 0.15, 0),
        spread = 0.35,
        size = 0.05,
        grow = 2.4,
        life = 0.8,
        gravity = 0.4,
        color = { 0.62, 0.58, 0.52, 0.22 },
    })
end

-- Blasen beim Tauchen, Gischt an den Händen, Tropfen aus nassen Kleidern. b = Körper aus skald/traverse
function S.tick(b, dt, m)
    b.cast -= dt
    if b.cast > 0 then return end
    local e = b.e
    if m == "dive" then
        b.cast = rand(0.25, 0.7)
        fx:burst({
            kind = "gischt",
            pos = e:bone("head") + e.forward * 0.12,
            count = 5,
            vel = UP * 0.7,
            spread = 0.18,
            size = 0.012,
            grow = 1.6,
            life = 1.6,
            gravity = -0.6,
            color = { 0.8, 0.95, 1, 0.5 },
        })
    elseif m == "swim" and vector.magnitude(flat(e.vel)) > 0.8 then
        b.cast = 0.16
        local w = world:water(e.pos.x, e.pos.z)
        for _, n in { "hand_l", "hand_r" } do
            local p = e:bone(n)
            if w and math.abs(p.y - w.y) < 0.09 then
                S.drops(v3(p.x, w.y, p.z), 9, 1.1, 0.5, 0.012)
                world:ripple(p, 0.12, 0.7)
            end
        end
    elseif e.wet > 0.35 and m ~= "swim" then
        b.cast = 0.10 + (1 - e.wet) * 0.6
        local names = { "hand_l", "hand_r", "hips", "fore_l", "shin_r", "head" }
        fx:burst({
            kind = "gischt",
            pos = e:bone(names[1 + math.floor(rand(0, #names - 0.001))]),
            count = 1,
            vel = v3(),
            spread = 0.12,
            size = 0.007,
            life = 0.7,
            gravity = 9,
            color = { 0.8, 0.9, 1, 0.7 },
        })
    end
end

return S
