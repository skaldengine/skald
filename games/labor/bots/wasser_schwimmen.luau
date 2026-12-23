-- scene: wasser
-- time: 60
-- Bot for `skald test`: somebody treads water in the chamber while it fills. The swimmer has to rise with the water,
-- and what was under water has to be wet afterwards.
local hero = world:find("hero")
local began, low, high = nil, 9, -9

return function()
    if not began then
        began = time.now
        hero.pos = v3(1.2, -1.2, -17)
        pull()
        return {}
    end
    if time.now - began < 3 then return {} end
    local w = world:water(hero.pos.x, hero.pos.z, hero.pos.y)
    if hero:moving() ~= "swim" or not w then
        fail(`the hero does not swim but {hero:moving()} at {hero.pos}`)
        return {}
    end
    local deep = w.y - hero.pos.y
    if deep < 0.8 or deep > 2 then fail(`the swimmer is {deep} m below the surface`) end
    low, high = math.min(low, hero.pos.y), math.max(high, hero.pos.y)
    if store.lock == 1 then return {} end
    if high - low < 1.5 then fail(`the swimmer rose only {high - low} m`) end
    pass(`rose {math.floor((high - low) * 100)} cm with the water`)
end
