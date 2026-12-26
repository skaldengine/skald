-- A crowd that walks, runs, stops and turns, each to its own goals. `fill(n)` sets how many there are.
local people = {}
local SIDE = 34

local function somewhere() return v3((rand() - 0.5) * 2 * SIDE, 0, (rand() - 0.5) * 2 * SIDE) end
local function pace() return if rand() < 0.3 then 4.6 else 1.7 end

function fill(n)
    while #people < n do
        local p = somewhere()
        p = v3(p.x, world:ground(p.x, p.z), p.z)
        local e = world:spawn({ character = "animation_hero", pos = p, rot = { rand() * 360, 0, 0 } })
        table.insert(people, { e = e, goal = somewhere(), wait = rand() * 2, speed = pace() })
    end
    store.people = #people
end

function start() fill(200) end

function tick(dt)
    for _, p in people do
        local way = flat(p.goal - p.e.pos)
        if p.wait > 0 then
            p.wait -= dt
            p.e.vel = v3()
        elseif vector.magnitude(way) < 1 then
            p.goal, p.wait, p.speed = somewhere(), rand() * 3, pace()
        else
            p.e.vel = vector.normalize(way) * p.speed
            turn(p.e, yaw_to(p.e.pos, p.goal), 360, dt)
        end
    end
end
