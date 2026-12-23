-- scene: flach_pixel
-- time: 40
-- 2D: läuft durch die ganze Höhle, springt über alles, was im Weg ist, und sammelt Funken ein.
local hero = world:find("hero")
local since, held, far = 0, 0, hero.pos.x

return function(dt)
    since, held = since + dt, held - dt
    if hero.pos.x > far + 0.3 then
        far, since = hero.pos.x, 0
    end
    if since > 6 then fail(`stuck at {hero.pos.x}, {hero.pos.y}`) end
    if hero.pos.x > 46 then
        if (store.embers or 0) < 1 then fail("no ember was picked up") end
        pass(`{store.embers} embers`)
    end
    local ahead = hero.pos + v2(0.9, 0.6)
    local wall = world:ray(hero.pos + v2(0, 0.6), v2(1, 0), 1.0, hero)
    local ground = world:ray(ahead, v2(0, -1), 1.6, hero)
    local block = wall and math.abs(wall.normal.x) > 0.8
    if held < -0.05 and (block or not ground) then
        -- Der zweite Sprung in der Luft kommt, sobald es nicht mehr höher geht
        if hero.grounded or hero.vel.y < 0.5 then held = 0.35 end
    end
    return { x = 1, y = 0, jump = held > 0 }
end
