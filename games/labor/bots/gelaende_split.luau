-- scene: gelaende
-- time: 60
-- Two people at one screen in the landscape, half a kilometre apart and walking away from each other. Both have solid
-- ground, plants around them and a picture of their own. Then one leaves, and the other walks on.
local hero, road = world:find("hero"), world:spline("pass")
local friend, from, began, left

-- Towards a point of the road a little further on, as input for the picture this one sees
local function along(who, eye, step)
    local to = road:at(road:nearest(who.pos) + step).pos
    local way = vector.normalize(flat(to - who.pos))
    local ahead = vector.normalize(flat(eye.target - eye.pos))
    return { x = vector.dot(way, vector.cross(ahead, UP)), y = vector.dot(way, ahead), sprint = true }
end
local function check(k, who)
    local eye = cam:view(k)
    local off = who.pos.y - road:at((road:nearest(who.pos))).pos.y
    if math.abs(off) > 1 then fail(`walker {k} is {off} m above the road at {who.pos}`) end
    local far = dist(eye.pos, who.pos)
    if far > 9 then fail(`the camera of walker {k} is {far} m away`) end
    local floor = world:ground(eye.pos.x, eye.pos.z)
    if eye.pos.y < floor then fail(`the camera of walker {k} is {floor - eye.pos.y} m below the ground`) end
    local _, _, seen, ahead = ui:project(who.pos + UP, k)
    if not (seen and ahead) then fail(`walker {k} is not in the own picture`) end
end

return function(dt)
    if not friend then
        friend, began = together(), time.now
        from = { hero.pos, friend.pos }
        if dist(from[1], from[2]) < 200 then fail("the two do not stand far enough apart") end
        for k, at in from do
            local all = #world:plants(at, 60)
            if all < 10 then fail(`only {all} plants around walker {k}`) end
        end
        return {}
    end
    local t = time.now - began
    if left then
        if cam.views ~= 1 then fail(`{cam.views} pictures after one has left`) end
        if t > 24 then pass("two walkers in one landscape, then one") end
        return along(hero, cam, -9)
    end
    if cam.views ~= 2 then fail(`{cam.views} pictures, not 2`) end
    if t > 1.5 then
        check(1, hero)
        check(2, friend)
    end
    if t > 20 then
        for k, who in { hero, friend } do
            local way = dist(who.pos, from[k])
            if way < 60 then fail(`walker {k} only got {way} m far in 20 seconds`) end
        end
        alone()
        left = true
        return {}
    end
    return { keys = along(hero, cam, -9), pad1 = along(friend, cam:view(2), 9) }
end
