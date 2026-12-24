-- Belongs to scenes/wandern.toml: somebody hikes to a place where the navigation mesh does not reach yet.
-- E shows the mesh and the way, F watches the hiker, mouse left sends her on.
local camera = require("skald/camera")

local hero, hiker = world:find("hero"), world:find("hiker")
local WALK, RUN = 1.9, 5.6
local watch, shown = false, false
goal = nil -- where she goes, found in start()

on("step", function(e)
    local under = if world:ground_kind(e.pos.x, e.pos.z) == "earth" then "gravel" else "grass"
    audio:hit("boot", under, clamp(0.3 + e.force * 0.5, 0, 1), { pos = e.pos })
end)

local function on_ground(p)
    return v3(p.x, world:ground(p.x, p.z), p.z)
end
-- Can anybody walk straight along there? No water, and nowhere steeper than 30 degrees
local function walkable(from, dir, far)
    local last = world:ground(from.x, from.z)
    for s = 4, far, 4 do
        local p = from + dir * s
        local y = world:ground(p.x, p.z)
        if math.abs(y - last) > 2.3 or world:water(p.x, p.z) then return false end
        last = y
    end
    return true
end
-- A start within sight of nobody and a place `far` metres further on
local function find(far)
    for away = 110, 420, 15 do
        for yaw = 0, 345, 15 do
            local from = hero.pos + dir_of(yaw) * away
            for turn = 0, 345, 15 do
                local dir = dir_of(turn)
                if dist(from + dir * far, hero.pos) > 150 and walkable(from, dir, far) then
                    return on_ground(from), on_ground(from + dir * far)
                end
            end
        end
    end
    error(`nobody can walk {far} m straight ahead around the hero`)
end

function start()
    if world.restored then return end
    hiker.pos, goal = find(260)
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 14, 4.6
    cam:cut()
end
-- Off she goes. For the bot faster than anybody hikes
function hike(speed)
    hiker:go_to(goal, { speed = speed or 2.2 })
end
-- To the other side of the river: the bridge of the pass road is out of the way, and she takes it all the same
function across()
    local road, near = world:spline("pass"), nil
    for s = 60, road.length - 60, 3 do
        local p = road:at(s).pos
        local high = p.y - world:ground(p.x, p.z) > 1.2
        if high and (not near or dist(p, hero.pos) < dist(road:at(near).pos, hero.pos)) then near = s end
    end
    if not near then error("the road 'pass' has no bridge") end
    local a, b, deck = road:at(near - 60), road:at(near + 60), road:at(near).pos.y
    -- A bridge lies at least 1.4 m above the water
    local function dry(p)
        return world:ground(p.x, p.z) > deck - 1
    end
    for _, side in { 110, -110, 80, -80 } do
        local from, to = a.pos + a.right * side, b.pos + b.right * side
        if dry(from) and dry(to) then
            hiker.pos, goal = on_ground(from), on_ground(to)
            hero.pos = on_ground(from + a.dir * -6)
            cam:cut()
            return
        end
    end
    error("there is no dry place beside the bridge")
end
-- For a picture: the mesh around her, from above
function show()
    nav:show("mesh,paths")
    watch, shown = true, true
    cam.pos, cam.target = hiker.pos + v3(0, 26, 30), hiker.pos
    cam:cut()
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    if input:pressed("attack") then
        if hiker.going == "there" then hiker.pos, goal = goal, hiker.pos end
        hike()
    end
    if input:pressed("use") then
        shown = not shown
        nav:show(if shown then "mesh,paths" else "off")
    end
    if input:pressed("block") then
        watch = not watch
        cam:cut()
    end
    if store.quiet then return end
    if watch then
        hero.vel = v3()
        camera.follow(hiker, nil, dt)
        return
    end
    walk(dt)
    camera.follow(hero, nil, dt)
end

function draw()
    if store.quiet then return end
    ui:text(28, 1032, "Mouse left  Send her off      E  Show the mesh      F  Watch her", {
        size = 17, color = { 1, 1, 1, 0.5 }, shadow = 0.8,
    })
    local left = string.format("%.0f m to go", dist(hiker.pos, goal))
    ui:text(1892, 1032, left, { size = 17, align = 1, color = { 1, 1, 1, 0.5 }, shadow = 0.8 })
end
