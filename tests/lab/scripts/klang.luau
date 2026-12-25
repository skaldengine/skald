-- Belongs to scenes/klang.toml: walk from the meadow through the tunnel into the cave and listen.
local camera = require("skald/camera")

local hero, door = world:find("hero"), world:find("door")
local DOOR, HOME = v3(6.42, 1.1, 8), door.yaw
local FALL = v3(-3.5, 1.5, -49)
local WALK, RUN = 1.7, 4.4
local open, goal = 0, 0 -- the tavern door, 0 = shut, 1 = open
local hint, seen = 0, false
local part = "open"

local function in_tavern(p) return math.abs(p.x - 9.5) < 3.05 and math.abs(p.z - 8) < 2.65 end
-- The worn path is painted into the meadow, so the script knows where it runs
local function on_path(p)
    local way = math.abs(p.x - 0.5 * math.sin(p.z * 0.25)) < 0.95
    return p.z > 0.5 and (way or (math.abs(p.z - 8) < 0.9 and p.x > 0 and p.x < 6.4))
end

on("step", function(e)
    if e.who ~= hero then return end
    local under = if in_tavern(e.pos) then "wood" elseif on_path(e.pos) then "gravel" else e.pos
    audio:hit("boot", under, clamp(0.35 + e.force * 0.5, 0, 1), { pos = e.pos })
end)

local function toggle()
    goal = 1 - goal
    audio:play(if goal > 0.5 then "klang_door_open" else "klang_door_close", { pos = DOOR })
end

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 8, 3.4
    music:play("klang", { fade = 3 })
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function walk(dt)
    -- Input is relative to the camera: y = forward, x = right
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

-- The deeper into the hill, the darker the score. Near the fall it swells, and the first look
-- at it gets a motif of its own.
local function score()
    local z = hero.pos.z
    local now = if part == "open" and z < -9 then "deep" elseif part == "deep" and z > -4 then "open" else part
    if now ~= part then
        part = now
        music:part(part, { at = "bar", fade = 1.5 })
    end
    local near = smooth((26 - vector.magnitude(hero.pos - FALL)) / 18)
    local speed = clamp(vector.magnitude(hero.vel) / RUN, 0, 1)
    music:intensity(if part == "deep" then near else 0.32 + 0.6 * speed)
    if not seen and z < -31 then
        seen = true
        music:sting("vista")
    end
end

function tick(dt)
    walk(dt)
    camera.follow(hero, nil, dt)
    score()
    -- Gusts: slow, never the same, and the same in every run
    local t = time.now
    local waves = 0.3 * math.sin(t * 0.31) + 0.2 * math.sin(t * 0.73 + 1) + 0.12 * math.sin(t * 1.9)
    audio:set("gust", clamp(0.45 + waves, 0, 1))
    if open ~= goal then
        open += clamp(goal - open, -dt / 0.9, dt / 0.9)
        audio:portal("tavern", smooth(open))
    end
    door.yaw = HOME - 105 * smooth(open)
    local near = dist(hero.pos, DOOR) < 2.0
    hint = damp(hint, if near then 1 else 0, 8, dt)
    if near and input:pressed("use") then toggle() end
end

function draw()
    if hint < 0.02 then return end
    local x, y, visible = ui:project(DOOR + UP * 0.35)
    if visible then
        local word = if goal > 0.5 then "E  Close" else "E  Open"
        ui:text(x, y, word, { size = 22, align = 0.5, color = { 1, 0.93, 0.82, hint }, shadow = 0.8 })
    end
end
