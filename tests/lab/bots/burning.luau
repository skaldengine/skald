-- scene: burning
-- time: 120
-- Bot for `skald test`: the fire takes everything in the row in order, the hay is gone, the crate behind the wall is
-- untouched.
local FUEL = 6

return function(dt)
    if world:find("saved").burning > 0 then fail("the fire got through the wall") end
    if time.now > 115 then fail(`after 115 s only {store.burnt} of {FUEL} are burnt, lit were: {store.lit}`) end
    if store.burnt >= FUEL then
        if string.sub(store.lit, 1, 12) ~= "first second" then fail(`the wrong order: {store.lit}`) end
        local hay, first = world:find("hay"), world:find("first")
        if hay.visible then fail("the hay is still there") end
        if first.burnt < 1 or first.tint[1] > 0.4 then fail("the first crate is not black") end
        if world:heat_at(first.pos + v3(0, 0.5, 0)) > 0.05 then fail("it is still hot where nothing burns") end
        pass(`all {FUEL} burnt down after {math.floor(time.now)} s`)
    end
    return {}
end
