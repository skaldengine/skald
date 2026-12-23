-- scene: start
-- time: 330
-- Bot for `skald test`: plays with mouse and keys like somebody would: frames all workers, sends them to the ore,
-- builds towers where the next raid comes from. The core has to stand after the last raid.
local score = require("skald/score")
local health = require("skald/health")
local B = data("balance")
local core = world:find("core")
local todo, hold, last = {}, 0, {}
local built, sent = 0, false
-- On the ways from west, north and east, close enough to the core to be seen
local SPOTS = {
    v3(-6, 0, 2.5), v3(2.5, 0, -6), v3(6, 0, 3), v3(-5, 0, -1.5), v3(-2, 0, -5.5), v3(5.5, 0, -1.5), v3(-3.5, 0, 5),
    v3(0, 0, 6), v3(5, 0, 6),
}

on("phase", function(ev)
    if ev.name ~= "over" then return end
    if health.of(core).dead then fail(`the core is lost after {math.floor(time.now)} s with {built} towers`) end
    pass(`the core holds after {math.floor(time.now)} s: {built} towers, {#world:all("worker")} workers`)
end)
local function add(o, frames)
    for _ = 1, frames or 1 do
        table.insert(todo, o)
    end
end
local function at(p)
    local x, y = ui:project(p)
    return x, y
end
return function()
    if #todo > 0 then return table.remove(todo, 1) end
    hold -= time.dt
    if hold > 0 then return { pad = false, pointer_x = ui.width / 2, pointer_y = 540 } end
    hold = 0.5
    local rest = { pad = false, pointer_x = ui.width / 2, pointer_y = 540 }
    if not sent and time.now > 1 then
        sent = true
        -- A frame around the core, then onto the ore
        add({ pad = false, pointer_x = ui.width / 2 - 330, pointer_y = 250, select = true }, 3)
        add({ pad = false, pointer_x = ui.width / 2 + 330, pointer_y = 860, select = true }, 3)
        add({ pad = false, pointer_x = ui.width / 2 + 330, pointer_y = 860 }, 2)
        local x, y = at(world:all("ore")[1].pos)
        add({ pad = false, pointer_x = x, pointer_y = y }, 2)
        add({ pad = false, pointer_x = x, pointer_y = y, order = true }, 2)
        add(rest, 2)
        return rest
    end
    local ore, workers = score.get("ore"), #world:all("worker")
    if workers < 7 and ore >= B.worker.cost and (built > 0 or workers < 6) then
        add({ pad = false, pointer_x = ui.width / 2, pointer_y = 540, worker = true }, 2)
        add(rest, 2)
    elseif ore >= B.turret.cost and built < #SPOTS then
        built += 1
        local x, y = at(SPOTS[built])
        add({ pad = false, pointer_x = x, pointer_y = y, turret = true }, 1)
        add({ pad = false, pointer_x = x, pointer_y = y }, 3)
        add({ pad = false, pointer_x = x, pointer_y = y, select = true }, 2)
        add({ pad = false, pointer_x = x, pointer_y = y }, 3)
    end
    return rest
end
