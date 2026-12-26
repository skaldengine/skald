-- scene: trench
-- time: 20
-- Bot for `skald test`: what is dug is lower for everything: the ground, the hero, a crate, the plants. A road stays.
local hero = world:find("hero")
local step, t, out = 0, 0, nil
local function need(ok, what)
    if not ok then fail(what) end
end
local function near(a, b, by, what)
    need(math.abs(a - b) < by, `{what}: {a} instead of {b}`)
end

return function()
    t += 1
    if step == 0 and t > 20 then
        out = show()
        local pit, heap = place + v3(-10, 0, -3), place + v3(-3.5, 0, -4)
        near(world:dug(pit), -1.8, 0.02, "depth of the pit")
        near(world:dug(heap), 1.5, 0.25, "height of the heap")
        need(out.pit > 15 and out.pit < 40, `the pit has {out.pit} m³`)
        need(out.heap < -5, `the heap has {out.heap} m³`)
        need(out.crater < -0.8, `the crater is {-out.crater} m deep`)
        near(world:ground(place.x + 5, place.z - 5), place.y + 0.3, 0.05, "height of the flat place")
        need(world:ground_kind(pit.x, pit.z) == "earth", "there is no earth in the pit")
        for _, p in world:plants(pit, 1.5) do
            fail(`a {p.name} still stands in the pit`)
        end
        -- A road is a ribbon of its own. It would hang in the air
        local road = world:spline("pass")
        local on = road:at((road:nearest(place))).pos
        near(world:dig(on, 1, 1), 0, 0.01, "earth from the middle of the road")
        step, t = 1, 0
    elseif step == 1 and t > 90 then
        local pit = place + v3(-10, 0, -3)
        local c = world:all("crate")[1]
        need(c and c.pos.y - world:ground(c.pos.x, c.pos.z) < 0.6, "the crate hangs in the air")
        near(world:ground(pit.x, pit.z, pit.y + 1), world:ground(pit.x, pit.z), 0.05, "what carries in the pit")
        hero.pos = v3(pit.x, world:ground(pit.x, pit.z) + 0.05, pit.z)
        step, t = 2, 0
    elseif step == 2 and t > 40 then
        near(hero.pos.y, world:ground(hero.pos.x, hero.pos.z), 0.1, "the hero in the pit")
        need(world:dug(hero.pos) < -1, "the hero left the pit")
        -- Filled again it is as it was, but for the grass
        local pit = place + v3(-10, 0, -3)
        world:dig(pit, 2.6, -1.8, { flat = 0.7 })
        near(world:dug(pit), 0, 0.02, "the filled pit")
        pass(string.format("%.1f m³ out of the pit, %.1f m³ on the heap", out.pit, -out.heap))
    end
    return {}
end
