-- scene: wandern
-- time: 150
-- Bot for `skald test`: the goal lies on the other side of the river. Going straight at it would end in the water, so
-- she has to know of the bridge before the navigation mesh reaches it.
local hiker = world:find("hiker")
local t, trouble, long, last = 0, {}, 0, nil

for _, name in { "blocked", "stuck" } do
    on(name, function(e)
        if e.who == hiker then table.insert(trouble, `{name} at {e.pos}`) end
    end)
end

return function()
    t += 1
    if t == 5 then across() end
    if t == 25 then hike(5.6) end
    if t < 35 then return {} end
    if #trouble > 0 then fail(`{trouble[1]}, {dist(hiker.pos, goal)} m before the goal`) end
    long += if last then dist(last, hiker.pos) else 0
    last = hiker.pos
    local water = world:water(hiker.pos.x, hiker.pos.z)
    if water and hiker.pos.y < water.y - 1.1 then fail(`she walks through the river at {hiker.pos}`) end
    if hiker.going == "there" then pass(string.format("%.0f m in %.0f s", long, time.now)) end
    if time.now > 145 then fail(`after 145 s she still has {dist(hiker.pos, goal)} m to go`) end
    return {}
end
