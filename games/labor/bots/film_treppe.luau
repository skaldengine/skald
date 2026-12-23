-- scene: bewegung
-- time: 30
-- Nur für Filme: den steilen Hang und die Treppe hinauf und hinunter
local hero = world:find("hero")
local t, k = 0, 1
local WAY = { v3(0, 0, -3), v3(0, 0, -11), v3(0, 0, -3), v3(10, 0, -6), v3(10, 0, -16), v3(10, 0, -7) }
return function(dt)
    t += dt
    if t < 0.1 then look_from(v3(-3.2, 1.2, 0.4)) end
    if k > #WAY then
        pass(string.format("%.2f", t))
        return { x = 0, y = 0 }
    end
    local way = flat(WAY[k] - hero.pos)
    if vector.magnitude(way) < 0.3 then
        k += 1
        print(string.format("%d ab %.2f", k, t))
        return { x = 0, y = 0 }
    end
    way = vector.normalize(way)
    local a = vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(way, vector.cross(a, UP)), y = vector.dot(way, a), walk = k < 6 }
end
