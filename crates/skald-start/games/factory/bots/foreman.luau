-- scene: start
-- time: 420
-- Bot for `skald test`: builds what is missing for boards. The first belt it draws with the mouse, like anybody would,
-- then it follows a plan, pays for every piece and lets the clock run fast.
local build = require("skald/builder")
local desk = require("desk")
local view = require("skald/overview")
local todo, state, next_look = {}, "wait", 0
local rest = { pad = false, pointer_x = 960, pointer_y = 500 }
local before = sim:count("belts")
-- Copper from the south becomes coils, iron comes over from the line that is there. In this order, as money allows
local PLAN = {
    { "digger", v3(-18, 0, 16), 0, "copper_ore" },
    { "belt", { v3(-16.5, 0, 16.5), v3(-10.5, 0, 16.5) } },
    { "arm", v3(-9.5, 0, 16.5), 270 },
    { "furnace", v3(-8, 0, 16), 0, "copper_sheet" },
    { "arm", v3(-6.5, 0, 16.5), 270 },
    { "pole", v3(-10.5, 0, -1.5), 0 },
    { "pole", v3(-10.5, 0, 6.5), 0 },
    { "pole", v3(-10.5, 0, 13.5), 0 },
    { "pole", v3(-17.5, 0, 13.5), 0 },
    { "pole", v3(-2.5, 0, 13.5), 0 },
    { "pole", v3(-3.5, 0, -9.5), 0 },
    { "fitter", v3(-4.5, 0, 16.5), 0, "coil" },
    { "arm", v3(-2.5, 0, 16.5), 270 },
    { "fitter", v3(-0.5, 0, 16.5), 0, "board" },
    { "arm", v3(-0.5, 0, -10.5), 180 },
    { "belt", { v3(-0.5, 0, -9.5), v3(-0.5, 0, 13.5) } },
    { "arm", v3(-0.5, 0, 14.5), 180 },
    { "arm", v3(1.5, 0, 16.5), 270 },
    { "belt", { v3(2.5, 0, 16.5), v3(12.5, 0, 16.5), v3(12.5, 0, -9.5) } },
    { "panel", v3(-14.5, 0, -4.5), 0 },
    { "panel", v3(-14.5, 0, -0.5), 0 },
}

on("phase", function(ev)
    if ev.name ~= "done" then return end
    pass(string.format("%d boards after %.0f minutes, %.0f money", desk.sold, sim.time / 60, sim.money))
end)
local function add(o, frames)
    for _ = 1, frames do table.insert(todo, o) end
end
local function point(at, down)
    local x, y = ui:project(at)
    rest = { pad = false, pointer_x = x, pointer_y = y }
    add(rest, 3)
    if down then add({ pad = false, pointer_x = x, pointer_y = y, select = true }, 3) end
end
local function press(what)
    local p = desk.places[what]
    rest = { pad = false, pointer_x = p.x, pointer_y = p.y }
    add(rest, 3)
    add({ pad = false, pointer_x = p.x, pointer_y = p.y, select = true }, 2)
    add(rest, 3)
end
-- One piece of the plan, false while the money is missing
local function piece(p)
    local what, at, yaw, recipe = p[1], p[2], p[3], p[4]
    if type(at) == "table" then
        local t = sim:run(what, at, { try = true })
        if t.cost > sim.money then return false end
        t = sim:run(what, at)
        if not t.built then fail(`the {what} was not laid: {t.why}`) end
        return true
    end
    if sim:about(what).cost.money > sim.money then return false end
    local id, why = sim:build(what, at, yaw)
    if not id then fail(`the {what} at {at} was not built: {why}`) end
    if recipe then
        local ok, no = sim:tune(id, { recipe = recipe })
        if not ok then fail(`the {what} does not make {recipe}: {no}`) end
    end
    return true
end
return function(dt)
    if #todo > 0 then return table.remove(todo, 1) end
    if state == "wait" and time.now > 1.5 then
        state = "draw"
        press("belt")
    elseif state == "draw" then
        state = "drawn"
        if build.what ~= "belt" then fail(`a click on the button did not take the belt, but {build.what}`) end
        point(v3(2.5, 0, -3.5), true)
        local x, y = ui:project(v3(7.5, 0, -3.5))
        add({ pad = false, pointer_x = x, pointer_y = y, select = true }, 4)
        rest = { pad = false, pointer_x = x, pointer_y = y }
        add(rest, 3)
    elseif state == "drawn" then
        state = "plan"
        local n = sim:count("belts") - before
        if n ~= 6 then fail(`drawing with the mouse laid {n} belts and not 6, ground under the pointer {view.at}`) end
        sim:clear({ v3(1, 0, -5), v3(9, 0, -5), v3(9, 0, -2), v3(1, 0, -2) })
        add({ pad = false, pointer_x = rest.pointer_x, pointer_y = rest.pointer_y, stop = true }, 2)
        add(rest, 2)
    elseif state == "plan" then
        sim.speed = 10
        while #PLAN > 0 and piece(PLAN[1]) do table.remove(PLAN, 1) end
        if #PLAN == 0 then state = "watch" end
    elseif state == "watch" then
        next_look -= dt
        if next_look <= 0 then
            next_look = 20
            print(string.format("%d boards, %.0f money, %s", desk.sold, sim.money, sim:stuck() or "nothing is stuck"))
        end
    end
    return rest
end
