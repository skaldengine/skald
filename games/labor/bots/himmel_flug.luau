-- scene: himmel_flug
-- time: 70
-- Bot for `skald test`: the round of the serpent leads through clear air and through clouds, the script is told which
-- is which, and it neither rains nor gets foggy above the clouds.
local serpent = world:find("serpent")
local clear, thick, low, high = 0, 0, math.huge, -math.huge

return function(dt)
    local p = serpent.pos
    local c = world.weather:cloud(p)
    if c < 0 or c > 1 then fail(`cloud density {c}`) end
    if (p.y < 430 or p.y > 1450) and c > 0 then fail(`a cloud at a height of {p.y} m`) end
    if c < 0.05 then clear += dt end
    if c > 0.5 then thick += dt end
    low, high = math.min(low, p.y), math.max(high, p.y)
    if time.now > 60 then
        if low > 430 or high < 1100 then fail(`the serpent only flew between {low} and {high} m`) end
        if clear < 5 or thick < 5 then fail(`{clear} s of clear air, {thick} s in clouds`) end
        pass(`{math.floor(clear)} s of clear air, {math.floor(thick)} s in clouds`)
    end
    return {}
end
