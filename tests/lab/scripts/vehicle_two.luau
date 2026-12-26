-- Two wheels and two belts. Untouched, the motorcycle and the bicycle ride rounds and the bulldozer works. Whoever
-- takes the handlebar can fall: the rider gets up, picks the machine up and rides on.
local drive = require("skald/drive")
local KINDS = { "motorcycle", "bicycle", "bulldozer" }
-- Where the seat, the pegs and the handlebar are, in the axes of the machine
local SEATS = {
    motorcycle = {
        at = v3(0, 0.88, 0.34),
        legs = { 0.08, 0.48 },
        out = v3(-0.7, 0, 0.2),
        wheel = { at = v3(0, 1.06, -0.30), tilt = 60, radius = 0.35, round = 0.018 },
    },
    bicycle = {
        at = v3(0, 1.0, 0.36),
        legs = { 0.26, 0.74 },
        out = v3(-0.7, 0, 0.1),
        wheel = { at = v3(0, 1.03, -0.29), tilt = 60, radius = 0.28, round = 0.016 },
    },
}
local RIDERS = { motorcycle = "rider", bicycle = "cyclist" }
local MIDDLE = v3(-190, 0, 190)
store.still = nil
store.machines = { who = 1, hands = false, falls = 0 }
local all, courses = {}, {}
for i, n in KINDS do
    all[i] = world:find(n)
end

local function mount(e, seconds)
    local who = RIDERS[e.name]
    if not who then return end
    local seat = table.clone(SEATS[e.name])
    seat.seconds = seconds
    world:find(who):sit(e, seat)
end
-- A round of so many metres about the middle of the yard, from where the machine stands
local function ring(e, wide, deep)
    local p, points = e.pos - MIDDLE, {}
    local from = math.atan2(p.z / deep, p.x / wide)
    for k = 1, 48 do
        local a = from + k * math.pi / 12
        local x, z = MIDDLE.x + math.cos(a) * wide, MIDDLE.z + math.sin(a) * deep
        table.insert(points, v3(x, world:ground(x, z), z))
    end
    return points
end
local function send(e)
    local o = { surface = "asphalt" }
    if e.name == "motorcycle" then
        o.level, o.pace = 0.6, 13
        courses[e.name] = e.car:course(ring(e, 32, 24), o)
    elseif e.name == "bicycle" then
        o.level, o.pace = 0.4, 5
        courses[e.name] = e.car:course(ring(e, 15, 11), o)
    end
end
for _, e in all do
    mount(e, 0)
    send(e)
end

on("thrown", function(e)
    store.machines.falls += 1
    store.machines.hands = false
    go(function()
        wait(4)
        e.who.car:place(e.who.car.pos + v3(0, 0.05, 0))
        mount(e.who, 0.9)
        wait(1)
        send(e.who)
    end)
end)

-- Forwards, a turn on the spot, backwards
local function work(c)
    local t = time.now % 14
    c.throttle, c.brake, c.steer = 0, 0, 0
    if t < 4 then
        c.throttle = 0.35
    elseif t < 5 then
        c.brake = if c.speed > 0.2 then 0.5 else 0
    elseif t < 11 then
        c.steer = 0.7
    end
end
local function touched()
    return math.abs(input.x) + math.abs(input.y) > 0.2 or input:down("throttle") or input:down("brake")
end

function tick(dt)
    local s = store.machines
    for i = 1, 3 do
        if input:pressed("weapon_" .. i) then
            s.who, s.hands = i, false
            send(all[i])
        end
    end
    if touched() then s.hands = true end
    for i, e in all do
        local mine = i == s.who and s.hands
        local c = courses[e.name]
        if mine then
            drive.input(e.car, dt)
        elseif e.name == "bulldozer" then
            work(e.car)
        elseif c and not e.car.fallen then
            if c:drive(dt) < 12 then send(e) end
        end
    end
    if not store.still then drive.camera(all[s.who].car, dt) end
end
on_draw(function()
    if store.still then return end
    drive.hud(all[store.machines.who].car)
    local look = { size = 17, color = { 1, 1, 1, 0.6 }, shadow = 0.8 }
    ui:text(28, 1032, "1 motorcycle   2 bicycle   3 bulldozer", look)
end)
