-- Die Klamm, der Vorhang aus Wasser: Wellen, Gischt, Nässe, und dahinter gewöhnen sich die Augen ans Dunkel.
local P = require("klamm/stand")
local K = require("kamera")
local O = P.O
local spritz = 0

return function(dt)
    local h = P.h
    local p = h.e.pos
    local d = p.z - O.vorhang
    if math.abs(d) < 1.6 then
        local v = world:water(p.x, p.z)
        if v then world:ripple(v3(p.x, v.y, p.z), 0.5, 0.7) end
        spritz -= dt
        if spritz < 0 and math.abs(d) < 0.8 then
            spritz = 0.03
            -- Das Wasser zerplatzt auf Schultern und Helm
            fx:burst {
                kind = "gischt",
                pos = p + v3(rand(-0.3, 0.3), 1.75, rand(-0.15, 0.15)),
                count = 9,
                vel = v3(0, 1.2, 0),
                spread = 2.0,
                size = 0.014,
                grow = 2.5,
                life = 0.45,
                gravity = 9,
                color = { 0.85, 0.92, 1, 0.35 },
            }
        end
        if not P.nass then
            P.nass = true
            audio:play("schritt_wasser", { pos = p, vol = 0.9 })
            h.e:flinch(v3(0, -1.2, 0))
        end
    elseif math.abs(d) > 3 then
        P.nass = false
    end
    -- Drinnen gewöhnen sich die Augen ans Dunkel, die Kamera rückt heran
    local i = clamp((O.vorhang - cam.pos.z) / 7, 0, 1)
    world.env.exposure = lerp(O.hell[1], O.hell[2], i)
    K.abstand = lerp(4.7, 2.9, clamp((O.vorhang + 7 - p.z) / 7, 0, 1))
    K.seite = lerp(0.42, 0.22, i)
end
