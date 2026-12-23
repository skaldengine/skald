-- scene: start
-- time: 150
-- Bot for `skald test`: lets it rain once with the mouse, like anybody would. After that it helps whichever kind gets
-- rare, and lets the clock run fast.
local desk = require("desk")
local todo, wait_look, state = {}, 0, "wait"
local spot = v3(12, 0, 6)
local rest = { pad = false, pointer_x = 960, pointer_y = 600 }

on("phase", function(ev)
    local said = string.format("on day %d: %d hares, %d foxes", sim.day + 1, sim:count("hare"), sim:count("fox"))
    if ev.name == "kept" then pass(`both are here {said}`) end
    if ev.name == "over" then fail(`one kind is gone {said}. {sim:stuck() or ""}`) end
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
local function tool(what)
    for _, t in data("wildlife").tool do
        if t.what == what then return t end
    end
    return nil
end
local function think()
    if desk.left < 1 then return end
    if sim:count("hare") < 80 then
        desk.help(tool("hare"), v3(rand(-70, 70), 0, rand(-70, 70)))
    elseif sim:count("fox") < 5 then
        -- Where there is something to eat
        local prey = sim:find("hare", nil, 1)[1]
        desk.help(tool("fox"), sim:pos(prey))
    end
end
return function(dt)
    if #todo > 0 then return table.remove(todo, 1) end
    if state == "wait" and time.now > 1.5 then
        state = "tool"
        click(desk.places.rain.x, desk.places.rain.y)
    elseif state == "tool" then
        state = "place"
        if not desk.tool then fail("a click on the button did not take the tool") end
        local x, y = ui:project(spot)
        click(x, y)
    elseif state == "place" then
        state = "live"
        local grass = sim:layer("grass", spot)
        if grass < 0.8 then fail(string.format("a click brought no rain: the grass stands at %.2f", grass)) end
        add({ pad = false, pointer_x = rest.pointer_x, pointer_y = rest.pointer_y, stop = true }, 2)
        add(rest, 2)
    elseif state == "live" then
        sim.speed = 10
        wait_look -= dt
        if wait_look <= 0 then
            wait_look = 0.25
            think()
        end
    end
    return rest
end
