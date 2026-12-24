-- Traffic: untouched, the car drives rounds through it by itself. It asks the traffic for its way, stops at red
-- lights and keeps to the speed of the road. Take the wheel, and everybody else gets out of your way if they can.
local drive = require("skald/drive")
local player = world:find("player")
local car = player.car
local traffic = world:traffic()
-- The round: a place, and the direction in which it is passed
local ROUND = {
    { v3(200, 0, 30), v3(1, 0, 0) },
    { v3(400, 0, 340), v3(-0.3, 0, 1) },
    { v3(-20, 0, 420), v3(0, 0, -1) },
}
-- Pictures switch the camera and the writing off: `store.still = true`
store.still = nil
store.round = { goals = 0, hands = false }
local course, goal, wait = nil, 1, 0

local function touched()
    return math.abs(input.x) + math.abs(input.y) > 0.2 or input:down("throttle") or input:down("brake")
end
-- The lane that passes a place in this direction. Its height is that of the ground
local function lane(g)
    local p = g[1]
    return traffic:lane(v3(p.x, world:ground(p.x, p.z), p.z), g[2])
end
local function plan()
    local l = lane(ROUND[goal])
    local way = traffic:route(car.pos, l.pos, car.forward)
    course = if way and #way > 1 then car:course(way, { level = 0.45, pace = 16, surface = "asphalt" }) else nil
    wait = 2
end
local function next_goal()
    goal = goal % #ROUND + 1
    store.round.goals += 1
    plan()
end
-- As fast as the lane allows, and never past a red light
local function pace()
    local l = traffic:lane(car.pos, car.forward)
    local v = if l then l.speed else 10
    local color, metres = traffic:light(car.pos, car.forward)
    if color and color ~= "green" then
        local room = metres - 3.5
        local late = color == "yellow" and car.speed ^ 2 / 7 > room
        if not late and room > -3 then v = math.min(v, math.sqrt(5 * math.max(room, 0))) end
    end
    return math.max(v, 0)
end
plan()
drive.view = "chase"

function tick(dt)
    if not store.round.hands and touched() then store.round.hands = true end
    if store.round.hands then
        drive.input(car, dt)
    elseif course then
        course.pace = pace()
        local left = course:drive(dt)
        -- Somebody stands in the way and does not move: another way from here
        wait -= dt
        if left < 30 then
            next_goal()
        elseif course.lost > 12 and wait < 0 then
            plan()
        end
    else
        wait -= dt
        if wait < 0 then next_goal() end
    end
    if not store.still then drive.camera(car, dt) end
end
on_draw(function()
    if store.still then return end
    drive.hud(car)
    local l = traffic:lane(car.pos, car.forward)
    if not l or l.away > 6 then return end
    local look = { size = 22, color = { 1, 1, 1, 0.85 }, shadow = 0.8 }
    ui:text(40, 60, `{l.road}   {math.round(l.speed * 3.6)} km/h`, look)
end)
