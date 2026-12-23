-- Der Ort, Leben in der Luft: Staub im Lichtschacht. Was über den Schalen fliegt, ist ihr Effekt in der Szene.

local SCHACHT, stau = v3(0.424, 0.866, -0.265), 0

-- Staub tanzt im Licht, das schräg durch die Öffnung fällt
local function staub(dt)
    stau += dt * 46
    while stau > 1 do
        stau -= 1
        local w, r = rand(0, 2 * math.pi), 6.4 * math.sqrt(rand())
        local p = v3(math.cos(w) * r, 0, math.sin(w) * r) + SCHACHT * rand(0.4, 11)
        fx:burst({
            kind = "staub",
            pos = p,
            count = 1,
            area = { 0.5, 0.5, 0.5 },
            vel = v3(0.05, -0.05, 0.03),
            spread = 0.09,
            size = rand(0.008, 0.02),
            life = rand(5, 9),
            gravity = 0,
            drag = 0.1,
            wind = 0.25,
            color = { 1.3, 1.2, 1.0, 0.75 },
        })
    end
end

return function(dt)
    if cam.pos.z < 34 then
        staub(dt)
    end
end
