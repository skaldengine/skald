-- scene: umlicht
-- time: 40
-- Bot for `skald test`: opens the door, carries the torch into the house and out again, then walks into the cave.
local hero = world:find("hero")
local WAY = {
    v3(4.6, 0, 22), v3(7.4, 0, 22), v3(10.4, 0, 22.6), v3(7.4, 0, 22), v3(3.6, 0, 22), -- in and out
    v3(-1.9, 0, 27), v3(-1.8, 0, 41), -- into the cave
}
local at, began = 1, false
return function()
    if not began then
        began = true
        store.torch = true
        return { use = true }
    end
    if time.now < 1.8 then return {} end
    if dist(flat(hero.pos), WAY[at]) < 0.5 then at += 1 end
    if at == 4 and hero.pos.y < 0.3 then fail("the hero fell through the floor of the house: " .. hero.pos.y) end
    if at > #WAY then pass("through the door, around the house and into the cave") end
    local goal = WAY[math.min(at, #WAY)]
    local d, ahead = vector.normalize(flat(goal - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = at > 4 }
end
