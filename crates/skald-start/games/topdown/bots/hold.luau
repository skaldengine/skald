-- scene: start
-- time: 240
-- Bot for `skald test`: shoots the nearest it can see, keeps away from it, and has to survive three waves.
local hero = world:find("hero")
local health = require("skald/health")
local score = require("skald/score")
local player = require("skald/player")
local me = player.of(hero)
local waves, side, turnaround = 0, 1, 0

on("phase", function(ev)
    if ev.name == "pause" then
        waves += 1
        if waves == 3 then pass(`three waves in {math.floor(time.now)} s, {score.get("points")} points`) end
    end
end)
on("died", function(ev)
    if ev.who == hero then fail(`beaten in wave {waves + 1} with {score.get("points")} points`) end
end)

return function(dt)
    local best, far = nil, 100
    local away = v3()
    for _, e in world:all("enemy") do
        if health.of(e).dead then continue end
        local d = dist(e.pos, hero.pos)
        if d < far then best, far = e, d end
        if d < 7 then away += flat(hero.pos - e.pos) / (d * d) end
    end
    if not best then
        local home = v3(0, 0, 3) - hero.pos
        return if vector.magnitude(home) > 1 then { x = clamp(home.x, -1, 1), y = clamp(-home.z, -1, 1) } else {}
    end
    -- In circles, with the middle as the place to come back to
    turnaround -= dt
    if turnaround < 0 then side, turnaround = -side, rand(2, 4) end
    local to = vector.normalize(flat(best.pos - hero.pos))
    local way = away * 4 + vector.cross(to, UP) * side * 0.6 - flat(hero.pos) * 0.07
    if vector.magnitude(way) > 1 then way = vector.normalize(way) end
    -- From above the pointer aims
    local x, y = ui:project(best.pos + UP * 0.9)
    -- It plays by the rules of a person: nobody shoots at what is not in the picture
    local seen = x and x > 0 and x < ui.width and y > 0 and y < 1080
    return {
        x = way.x,
        y = -way.z,
        pad = false,
        pointer_x = x,
        pointer_y = y,
        attack = seen == true,
        dodge = far < 1.6,
    }
end
