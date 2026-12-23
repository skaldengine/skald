-- Belongs to scenes/wasser.toml. Pull the lever (E): the chamber fills, the boat rises, the gate opens and the surge
-- runs into the harbour. Step into the boat and steer it with the same keys that walk.
local camera = require("skald/camera")
local traverse = require("skald/traverse")

local hero, boat = world:find("hero"), world:find("boat")
local gate, sluice, handle = world:find("gate"), world:find("sluice"), world:find("handle")
local chains = {}
for k = 1, 4 do
    chains[k] = world:find(`chain_{k}`)
end
local harbour = world:pool("harbour")
local body = traverse.new(hero)
local shut, dry = gate.pos, sluice.pos
local LEVER = v3(5.0, 3.3, -11.0)
local TOP = 2.35 -- water in the chamber when the gate may open
local WALK, RUN = 1.9, 5.0

local gate_up, sluice_up, throw = 0, 0, 0 -- how far they are open, in metres, and where the handle stands, 0 to 1
local aboard, hint = false, 0

-- Level of the water in the chamber
function chamber()
    local w = world:water(0, -11, 2)
    return if w then w.y else -2.6
end

-- What the lever sets in motion. store.lock: nil = waiting, 1 = filling, 2 = gate open
local function lock(dt)
    local filling = store.lock == 1
    throw = damp(throw, if store.lock then 1 else 0, 5, dt)
    handle:rotate(0, -32 + 64 * throw)
    sluice_up = damp(sluice_up, if filling then 0.42 else 0, 1.6, dt)
    gate_up = math.min(gate_up + (if store.lock == 2 then 2.6 * dt else 0), 5.4)
    sluice.pos = dry + UP * sluice_up
    gate.pos = shut + UP * gate_up
    harbour:spring("canal", if filling then 9 else 0)
    for k, c in chains do
        c.pos = v3(c.pos.x, 3.5 + (if k < 3 then gate_up else sluice_up), c.pos.z)
    end
    if filling and chamber() > TOP then
        store.lock = 2
        boat:moor(nil)
        cam:shake(0.5)
    end
end

function pull()
    if store.lock then return end
    store.lock = 1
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

local function sail(dt)
    boat:steer(input.y, input.x)
    hero.vel = v3()
    turn(hero, boat.yaw, 200, dt)
end

function start()
    camera.yaw, camera.pitch, camera.dist = 215, 14, 4.6
    boat:moor(boat.pos, 0.35)
end

function tick(dt)
    lock(dt)
    aboard = hero.ground ~= nil and hero.ground.name == "boat"
    if aboard and store.lock == 2 then
        sail(dt)
        camera.dist = damp(camera.dist, 8, 1.5, dt)
        camera.follow(hero, nil, dt)
    else
        boat:steer(0, 0)
        if not body:control(dt) then walk(dt) end
        camera.dist = damp(camera.dist, 4.6, 1.5, dt)
        body:camera(nil, dt)
    end
    local near = dist(hero.pos, LEVER) < 1.6 and not store.lock
    hint = damp(hint, if near then 1 else 0, 8, dt)
    if near and input:pressed("use") then pull() end
end

function draw()
    body:draw()
    if hint > 0.02 then
        local x, y, visible = ui:project(LEVER + UP * 1.6)
        if visible then
            local look = { size = 22, align = 0.5, color = { 1, 0.95, 0.85, hint }, shadow = 0.8 }
            ui:text(x, y, "E  Open the sluice", look)
        end
    end
end
