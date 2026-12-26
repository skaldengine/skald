-- Belongs to scenes/glass_breakage.toml: attack throws a stone at the next pane, use puts in new ones.
local PANES = { "left", "right", "windscreen" }
local turn_of = 1
local stones = {}

-- Middle of a pane
function middle(name)
    if name == "windscreen" then return v3(2, 1.35, 0) end
    return world:find(name).pos + UP * 0.5
end
function throw(at)
    local from = cam.pos + v3(0.2, -0.2, -0.3)
    local way = at - from
    local b = world:spawn({
        model = "physics_ball",
        pos = from,
        scale = 0.25,
        mass = 0.6,
        collider = { shape = "sphere", size = { 0.2 }, material = "stone", fast = true },
    })
    local time_there = vector.magnitude(way) / 14
    b.speed = way / time_there + UP * 4.9 * time_there
    table.insert(stones, b)
    return b
end
function renew()
    for _, n in PANES do
        world:find(n):mend()
    end
    for _, b in stones do
        b:remove()
    end
    stones = {}
end

function tick()
    if input:pressed("attack") then
        throw(middle(PANES[turn_of]))
        turn_of = turn_of % #PANES + 1
    end
    if input:pressed("use") then renew() end
end
