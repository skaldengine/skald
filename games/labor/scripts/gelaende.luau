-- Belongs to scenes/gelaende.toml: walk through a landscape, or let the camera fly over it with E.
local camera = require("skald/camera")

local hero = world:find("hero")
local road = world:spline("pass")
local WALK, RUN, FLY = 1.9, 5.6, 32
local STEPS = { gravel = "gravel", pebbles = "gravel", road = "stone", rock = "stone" }
local flight -- metres along the road while the camera flies
local place, seen = nil, 0
local friend -- the second walker, see together()

on("step", function(e)
    if e.who ~= hero then return end
    local under = STEPS[world:ground_kind(e.pos.x, e.pos.z)] or "grass"
    audio:hit("boot", under, clamp(0.3 + e.force * 0.5, 0, 1), { pos = e.pos })
end)
on("region", function(e)
    if e.here and time.now > 2 then -- where one starts needs no sign
        place, seen = e.name, time.now
    end
end)

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 4, 4.2
    world.fade = 0
    tween(1.5, function(k) world.fade = k end)
end

-- Two people at one screen, half a kilometre apart: `skald eval "together()"`. The first has the keyboard, the second
-- a gamepad. Ground, plants and water are there for both
function together()
    if friend then return friend end
    local at = road:at(math.min(road:nearest(hero.pos) + 430, road.length - 60))
    friend = world:spawn({
        name = "friend",
        character = "gelaende_hero",
        pos = at.pos + UP * 0.1,
        rot = { yaw_to(v3(), at.dir), 0, 0 },
    })
    friend.tint = { 1.15, 0.9, 0.72, 1 }
    flight = nil
    input:apart(true)
    cam:split(2, { gap = 4 })
    local eye = cam:view(2)
    eye.fov = camera.fov
    eye.pos, eye.target = at.pos - at.dir * 4.2 + UP * 2.6, at.pos + at.dir * 3 + UP * 1.5
    eye:cut()
    return friend
end
function alone()
    if not friend then return end
    cam:split(1)
    input:apart(false)
    friend:remove()
    friend = nil
end

local function walk(who, keys, eye, dt)
    -- Input is relative to the camera: y = forward, x = right
    local ahead = vector.normalize(flat(eye.target - eye.pos))
    local way = ahead * keys.y + vector.cross(ahead, UP) * keys.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        who.vel = v3()
        return
    end
    who.vel = vector.normalize(way) * amount * (if keys:down("sprint") then RUN else WALK)
    turn(who, yaw_to(v3(), way), 480, dt)
end
-- The module looks after the first picture, this after the second
local function behind(who, eye, dt)
    local ahead, head = dir_of(who.yaw), who.smooth_pos + UP * camera.height
    local pos = head - ahead * camera.dist + UP * 0.9
    pos = v3(pos.x, math.max(pos.y, world:ground(pos.x, pos.z) + 0.4), pos.z)
    eye.pos = damp(eye.pos, pos, 4, dt)
    eye.target = head + ahead * 3
end

-- Above the road and along it, always a little higher than the ground
local function fly(dt)
    flight += FLY * dt
    if flight > road.length - 60 then
        flight = nil
        cam:cut()
        return
    end
    local here, ahead = road:at(flight), road:at(flight + 55)
    local pos = here.pos + v3(0, 9 + 5 * math.sin(flight * 0.004), 0)
    pos = v3(pos.x, math.max(pos.y, world:ground(pos.x, pos.z) + 5), pos.z)
    cam.pos = damp(cam.pos, pos, 1.6, dt)
    cam.target = damp(cam.target, ahead.pos + v3(0, 3, 0), 2.2, dt)
end

function tick(dt)
    if friend then
        walk(friend, input:device("pad1"), cam:view(2), dt)
        behind(friend, cam:view(2), dt)
    elseif input:pressed("use") then
        flight = if flight then nil else 0
        if flight then
            cam.pos, cam.target = road:at(0).pos + v3(0, 9, 0), road:at(55).pos + v3(0, 3, 0)
        end
        cam:cut()
    end
    if flight then
        hero.vel = v3()
        fly(dt)
    else
        walk(hero, if friend then input:device("keys") else input, cam, dt)
        camera.follow(hero, nil, dt)
    end
end

function draw()
    if store.quiet then return end
    local k = if place then clamp(1 - math.abs(time.now - seen - 2.5) / 1.5 + 0.67, 0, 1) else 0
    if k > 0 then
        ui:text(960, 200, place, { size = 44, align = 0.5, color = { 1, 1, 1, 0.9 * k }, shadow = 0.8 })
    end
    if friend then return end
    local hint = if flight then "E  Walk" else "E  Fly along the road"
    ui:text(28, 1032, hint, { size = 17, color = { 1, 1, 1, 0.5 }, shadow = 0.8 })
end
