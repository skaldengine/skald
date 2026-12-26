-- scene: glass_breakage
-- time: 20
-- Bot for `skald test`: panes stand until something hits them, a stone goes through, the frame keeps its splinters.
local step = 0
local left, right, screen = world:find("left"), world:find("right"), world:find("windscreen")

local function need(ok, what)
    if not ok then fail(what) end
end
-- What stands between both sides of a pane, straight through its middle?
local function through(name)
    return world:ray(middle(name) + v3(0, 0, 0.6), v3(0, 0, -1), 1.2)
end

return function()
    if step == 0 and time.now > 1 then
        for _, e in { left, right, screen } do
            need(not e.broken and e.standing == 1, `{e.name} broke by itself`)
        end
        need(through("left"), "a ray passes through a whole pane")
        left:smash(middle("left"), v3(0, 0, -8))
        throw(middle("right"))
        screen:smash(middle("windscreen"), v3(0, 0, -30))
        step = 1
    elseif step == 1 and time.now > 5 then
        need(left.broken, "a blow of 8 Ns did not break the window")
        need(left.standing > 0.05 and left.standing < 0.95, `{left.standing} of the window stands in its frame`)
        need(not through("left"), "there is no hole where the blow hit")
        need(right.broken, "the stone did not break the window")
        need(screen.broken and screen.standing == 0, `{screen.standing} of the windscreen floats`)
        left:crumble()
        step = 2
    elseif step == 2 and time.now > 7 then
        need(left.standing == 0, "splinters stay in the frame although the pane crumbled")
        renew()
        step = 3
    elseif step == 3 and time.now > 8 then
        need(not left.broken and not right.broken and not screen.broken, "a new pane is broken")
        need(through("right"), "a new pane does not stop a ray")
        pass("panes break, frames keep their splinters, new panes are whole")
    end
    return {}
end
