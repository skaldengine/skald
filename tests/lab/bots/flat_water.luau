-- scene: flat_water
-- time: 12
return function()
    if time.now < 8 then return end
    if (store.splashes or 0) < 2 then fail("the crates made no splash") end
    for i, c in world:all("crate") do
        if math.abs(c.pos.y + 0.5 - 4.1) > 0.6 then fail(`crate {i} does not float, it is at {c.pos.y}`) end
        if c.water < 0.2 or c.water > 0.95 then fail(`crate {i} is {c.water} under water`) end
    end
    pass("both crates float")
end
