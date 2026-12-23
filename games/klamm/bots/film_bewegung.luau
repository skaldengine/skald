-- scene: klamm
-- time: 60
-- Nur für Filme: gehen, laufen, wenden, halten, rennen, blocken und dabei ausweichen, zuschlagen
local t, k, u = 0, 0, 0
local PLAN = {
    { 1.0, {} },
    { 2.4, { y = 0.45 } },
    { 1.8, { y = 1 } },
    { 1.0, { x = -1 } },
    { 1.2, {} },
    { 1.3, { y = -1 } },
    { 1.2, { y = 1 } },
    { 2.0, { y = 1, sprint = true } },
    { 1.4, {} },
    { 1.4, { x = 0.7, block = true } },
    { 1.4, { x = -0.7, block = true } },
    { 0.6, {} },
    { 2.4, { attack = true } },
    { 1.0, { y = 1 } },
    { 1.0, { x = 1, dodge = true } },
    { 1.5, {} },
}
return function(dt)
    t += dt
    local P = spiel()
    if P.phase == "titel" then return { x = 0, y = 0, use = t > 3 and t % 1 < 0.1 } end
    if P.phase == "auffahrt" then return { x = 0, y = 0 } end
    if k == 0 then
        k = 1
        print(string.format("FILM ab %.2f", t))
    end
    u += dt
    if u >= PLAN[k][1] then k, u = k + 1, 0 end
    if k > #PLAN then
        pass(string.format("Film bis %.2f", t))
        k = #PLAN
    end
    local a = table.clone(PLAN[k][2])
    a.x, a.y = a.x or 0, a.y or 0
    if a.attack then a.attack = u % 0.45 < 0.05 end
    if a.dodge then a.dodge = u < 0.05 end
    return a
end
