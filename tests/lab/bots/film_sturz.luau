-- scene: bewegung_sturz
-- time: 30
-- For films only: a blow that costs steps, a fall onto the hands, getting up, a fall backward down the stairs
local PLAN = {
    { 0.8, function() blow(200) end },
    { 2.4, function() topple(v3(0, 0, -1)) end },
    { 4.4, function() world:find("hero"):rise() end },
    { 7.4, function()
        set_up(v3(0, 2.2, -10.2), 180)
        look_from(v3(3.8, 1.2, 1.6))
    end },
    { 7.7, function() topple(v3(0, 0, 1)) end },
}
local t, k = 0, 1
return function(dt)
    t += dt
    while PLAN[k] and t >= PLAN[k][1] do
        PLAN[k][2]()
        k += 1
    end
    if t > 10 then pass("filmed") end
    return {}
end
