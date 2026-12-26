-- scene: physics
-- time: 45
-- Bot for `skald test`: fires the catapult, blows up the wall, and checks that everything breaks, falls and settles.
local step, t = 0, 0
local function need(ok, what)
    if not ok then fail(what) end
end
return function()
    t = t + 1
    local tower, wall = world:find("tower"), world:find("wall")
    if step == 0 and time.now > 1.2 then
        -- Nothing may move or break before anybody touches it
        for _, n in { "tower", "wall", "scaffold", "pier0", "pier1" } do
            need(not world:find(n).broken, n .. " broke by itself: " .. table.concat(story, "; "))
        end
        for _, n in { "yoke", "axle" } do
            need(world:joint(n), "the joint " .. n .. " is gone")
        end
        for _, s in world:all("sack") do
            need(s.pos.y > 0.05 and s.pos.y < 1.3, `a sack lies at {s.pos.y} m`)
        end
        need(#world:all("bridge") > 8, "the bridge has too few planks")
        for _, p in world:all("bridge") do
            need(p.pos.y > 1.2, `a plank of the bridge lies at {p.pos.y} m`)
        end
        need(world:find("soldier2").pos.y > 1.3, "the soldier fell off the bridge")
        need(world:find("table").asleep or vector.magnitude(world:find("table").speed) < 0.1, "the table wanders about")
        need(fire(), "the catapult is not loaded")
        step = 1
    elseif step == 1 and time.now > 6 then
        need(tower.broken or world:find("scaffold").broken, "the ball hit nothing")
        blow_up(wall.pos + UP * 0.8 - wall.forward * 0.9)
        world:find("soldier1"):fall({ vel = v3(1, 4, -3) })
        step = 2
    elseif step == 2 and time.now > 8 then
        need(wall.broken and wall.standing < 0.9, "the wall withstood the blast")
        need(world:find("soldier1").down, "the soldier did not fall")
        tower:crumble()
        step = 3
    elseif step == 3 and time.now > 17 then
        need(not world:find("soldier1").down, "the soldier did not get up again")
        need(tower.standing == 0, "part of the tower floats")
        world:find("banner1"):unpin()
        step = 4
    elseif step == 4 and time.now > 21 then
        pass("yard demolished")
    end
    return {}
end
