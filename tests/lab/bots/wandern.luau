-- scene: wandern
-- time: 90
-- Bot for `skald test`: the navigation mesh reaches 64 m, the way 260 m. She arrives without being stuck once, and the
-- tiles behind her are gone.
local hiker = world:find("hiker")
local t, from, far, trouble = 0, nil, nil, {}

for _, name in { "blocked", "stuck" } do
    on(name, function(e)
        if e.who == hiker then table.insert(trouble, `{name} at {e.pos}`) end
    end)
end

return function()
    t += 1
    if t == 20 then
        from, far = hiker.pos, dist(hiker.pos, goal)
        if not nav:spot(from) then fail("there is no mesh around her") end
        if nav:spot(goal) then fail("the mesh reaches the goal from the start, so this proves nothing") end
        hike(5.6)
    end
    if t < 30 then return {} end
    if #trouble > 0 then fail(`{trouble[1]}, {dist(hiker.pos, goal)} m before the goal`) end
    if hiker.going == "there" then
        if dist(flat(hiker.pos), flat(goal)) > 1 then fail(`she stops {dist(hiker.pos, goal)} m before the goal`) end
        if nav:spot(from) then fail("the tiles where she began are still there") end
        pass(string.format("%.0f m in %.0f s", far, time.now))
    end
    if time.now > 85 then fail(`after 85 s she still has {dist(hiker.pos, goal)} m to go`) end
    return {}
end
