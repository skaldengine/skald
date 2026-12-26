-- scene: scenery
-- time: 40
-- Checks what a scene of several files, rows and prefabs promise: names, overrides, colliders, and that everything
-- on the cart follows it. Then the hero walks against a barrel of the smith's house, which is a row in a prefab.
local hero, cart = world:find("hero"), world:find("cart")
local barrel, start, lamp_start

local function near(a, b, what)
    if math.abs(a - b) > 0.02 then fail(`{what}: {a}, expected {b}`) end
end
local function check()
    if #world:all("house") ~= 6 then fail(`{#world:all("house")} houses instead of 6`) end
    if #world:all("tree") ~= 3200 then fail(`{#world:all("tree")} trees instead of 3200`) end
    if #world:all("lantern") ~= 9 then fail(`{#world:all("lantern")} lanterns instead of 9`) end
    near(world:find("baker/house").power, 9, "overridden light of the baker")
    near(world:find("baker/light/lamp").power, 12, "overridden light in a nested prefab")
    near(world:find("smith/light/lamp").power, 7, "light that nobody changed")
    if world:find("miller/wood") or world:find("empty/light/lamp") then fail("something left out is there") end
    near(world:find("elder/house").world_scale, 1.1, "scale of the elder's house")
    -- The second barrel: local (3.2, 2.8), turned by 78 degrees around the house
    for _, e in world:all("scenery_barrel") do
        if dist(flat(e.pos), flat(world:find("smith/house").pos)) < 4.4 and (not barrel or e.pos.z < barrel.pos.z) then
            barrel = e
        end
    end
    if not barrel then fail("no barrel beside the smith's house") end
    start, lamp_start = cart.pos, world:find("cart/lamp").pos
end

local state, since = "walk", 0
return function(dt)
    if not barrel then check() end
    since += dt
    if state == "walk" then
        local gap = dist(flat(hero.pos), flat(barrel.pos))
        if gap < 0.45 then fail("the hero stands inside a barrel") end
        if gap < 0.8 and since > 3 then state, since = "press", 0 end
        if since > 25 then fail(`did not reach the barrel, still {gap} m away at {hero.pos}`) end
    elseif since > 1.5 then
        local at = world:find("cart/lamp").pos
        local moved, lamp = dist(cart.pos, start), dist(at, lamp_start)
        if moved < 3 then fail(`the cart moved only {moved} m`) end
        if lamp < 2 then fail(`the lamp of the cart moved only {lamp} m`) end
        local gap = vector.magnitude(at - cart.pos) -- dist() leaves the height out
        if math.abs(gap - 2.05) > 0.15 then fail(`the lamp is {gap} m away from the axle, not 2.05 m`) end
        pass(`village complete, barrel holds, cart {math.floor(moved)} m away`)
    end
    local d, ahead = vector.normalize(flat(barrel.pos - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
