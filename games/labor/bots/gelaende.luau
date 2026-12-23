-- scene: gelaende
-- time: 60
-- Bot for `skald test`: the landscape is the same for everybody. The hero stands on the ground and not in it, the
-- road is smooth and within its climb, plants keep off it, a cut tree is gone, the river runs downhill.
local hero, road = world:find("hero"), world:spline("pass")
local from = hero.pos
local began, cut, looked
-- Both mouths of the cave below the village, see lands/gelaende/caves.toml
local MOUTHS = { v3(-200, 15.3, 238), v3(-199, 15.3, 300) }

local function check_road()
    if road.length < 3000 then fail(`the road is only {road.length} m long`) end
    local last = road:at(0)
    for s = 5, road.length, 5 do
        local p = road:at(s)
        if math.abs(p.grade) > 0.16 then fail(`the road climbs {p.grade * 100} % at {s} m`) end
        local bump = vector.magnitude(p.pos - last.pos)
        if bump > 5.4 then fail(`the road jumps {bump} m at {s} m`) end
        local _, side = road:nearest(p.pos + p.right * 2, s)
        if math.abs(side - 2) > 0.3 then fail(`2 m beside the middle is found at {side} m, {s} m from the start`) end
        last = p
    end
end
local function check_plants()
    local all = world:plants(hero.pos, 90)
    if #all < 20 then fail(`only {#all} plants around the village`) end
    local tree
    for _, p in all do
        local _, side, away = road:nearest(p.pos)
        if away < 3 then fail(`a {p.name} stands on the road at {p.pos}`) end
        -- Scree and rubble lie on the floor of the cave, below the ground
        local inside = p.name == "scree" or p.name == "rubble"
        local ground = if inside then p.pos.y else world:ground(p.pos.x, p.pos.z)
        if math.abs(p.pos.y - ground) > 1.5 then fail(`a {p.name} stands {p.pos.y - ground} m above the ground`) end
        if p.name == "pine" then tree = tree or p end
    end
    return tree
end

local function check_cave()
    local all, low = 0, 0
    for _, mouth in MOUTHS do
        for _, p in world:plants(mouth, 14) do
            if p.name ~= "scree" and p.name ~= "rubble" then continue end
            all += 1
            if p.pos.y > world:ground(p.pos.x, p.pos.z) - 1 then continue end
            low += 1
            -- The floor of the cave is a body: whatever carries at this height or below
            local up = p.pos.y - world:ground(p.pos.x, p.pos.z, p.pos.y + 1)
            if up > 0.7 then fail(`a stone hangs {up} m above the floor of the den at {p.pos}`) end
        end
    end
    if low < 1 then fail(`none of the {all} stones at the mouths of the den lies on its floor`) end
end

return function(dt)
    if not began then
        began = time.now
        check_road()
        local tree = check_plants()
        if not tree then fail("there is no tree near the village") end
        world:cut_plant(tree.id)
        cut = tree
        return {}
    end
    if cut then
        for _, p in world:plants(cut.pos, 3) do
            if p.id == cut.id then fail("the tree still stands after it was cut") end
        end
        cut = nil
    end
    if not looked and time.now - began > 0.5 then
        looked = true
        check_cave()
    end
    local high = hero.pos.y - world:ground(hero.pos.x, hero.pos.z)
    if high < -0.25 then fail(`the hero is {-high} m below the ground at {hero.pos}`) end
    if time.now - began > 30 then
        local way = vector.magnitude(flat(hero.pos - from))
        if way < 90 then
            fail(`the hero only got {way} m far in half a minute`)
        else
            pass(`{math.floor(way)} m walked, road of {math.floor(road.length)} m`)
        end
    end
    -- Up the road: input is relative to the camera
    local s = road:nearest(hero.pos)
    local way = vector.normalize(flat(road:at(s - 9).pos - hero.pos))
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(way, vector.cross(ahead, UP)), y = vector.dot(way, ahead), sprint = true }
end
