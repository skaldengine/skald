-- scene: start
-- time: 260
-- Bot for `skald test`: makes a town of the hamlet. The first house it builds with the mouse, like anybody would. After
-- that it does what the hints on the screen say, and lets the clock run fast.
local build = require("skald/builder")
local desk = require("desk")
local view = require("skald/overview")
local T = data("town")
local todo, wait_look, state, aim, first = {}, 0, "wait", nil, sim:count("buildings")
local rest = { pad = false, pointer_x = 960, pointer_y = 600 }

on("phase", function(ev)
    local said = string.format("on day %d with %d people, mood %.2f, %.0f in the treasury", math.floor(sim.day) + 1,
        sim:count("people"), sim:mean("people", "mood"), sim.money)
    if ev.name == "town" then pass(`a town {said}`) end
    if ev.name == "over" then fail(`everybody has left {said}`) end
end)
local function add(o, frames)
    for _ = 1, frames do
        table.insert(todo, o)
    end
end
local function click(x, y)
    rest = { pad = false, pointer_x = x, pointer_y = y }
    add(rest, 3)
    add({ pad = false, pointer_x = x, pointer_y = y, select = true }, 2)
    add(rest, 3)
end
-- From the crossing outwards until there is room. The place moves to the edge of a street, and near a crossing it may
-- move on to the other one when it is asked for again: only one that stays is good for a click
local function room(kind)
    for r = 10, 104, 4 do
        for a = 0, 350, 10 do
            local f = sim:fits(kind, v3(math.sin(math.rad(a)) * r, 0, math.cos(math.rad(a)) * r))
            local again = if f.ok then sim:fits(kind, f.pos) else f
            if again.ok and dist(again.pos, f.pos) < 0.1 then return f end
        end
    end
    return nil
end
local function raise(kind)
    if sim.money < sim:about(kind).cost.money then return false end
    local f = room(kind)
    if not f then fail(`there is no room for a {kind}: {sim:fits(kind, v3(30, 0, 12)).why}`) end
    local id, why = sim:build(kind, f.pos, f.yaw)
    if not id then fail(`the {kind} was not built: {why}`) end
    return true
end
local function think()
    local people = sim:count("people")
    local short = sim:shortage(people + 14)
    for _, t in T.tool do
        if t.what ~= "house" and (short[t.what] or 0) > 0.35 and raise(t.what) then return end
    end
    if people > 45 and sim:count("buildings", "kind == tavern") == 0 and raise("tavern") then return end
    if (sim:last("beds") or 10) < 8 and sim:count("buildings", "kind == house") * 7 < people + 16 then
        raise("house")
    end
end
-- Everything a click on the world depends on
local function why()
    local at = view.at
    local said = if at then sim:fits("house", at).why else "no ground under the pointer"
    if said == "" then said = "it would fit" end
    return string.format("tool %s %s, over a button %s, pointer %.0f %.0f of %.0f, ground %s, meant %s: %s",
        tostring(build.tool), tostring(build.what), tostring(view.over), rest.pointer_x, rest.pointer_y, ui.width,
        tostring(at), tostring(aim), said)
end
return function(dt)
    if #todo > 0 then return table.remove(todo, 1) end
    if state == "wait" and time.now > 1.5 then
        state = "tool"
        click(desk.places.house.x, desk.places.house.y)
    elseif state == "tool" then
        state = "place"
        local f = room("house")
        if not f then fail(`there is no room for a house: {why()}`) end
        if build.what ~= "house" then fail(`a click on the button did not take the house: {why()}`) end
        aim = f.pos
        local x, y = ui:project(aim)
        click(x, y)
    elseif state == "place" then
        if sim:count("buildings") ~= first + 1 then
            fail(`a click did not build the house: {why()}`)
        end
        state = "grow"
        add({ pad = false, pointer_x = rest.pointer_x, pointer_y = rest.pointer_y, stop = true }, 2)
        add(rest, 2)
    elseif state == "grow" then
        sim.speed = 100
        wait_look -= dt
        if wait_look <= 0 then
            wait_look = 0.5
            think()
        end
    end
    return rest
end
