-- scene: start
-- time: 60
-- Bot for `skald test`: walks through the gate to the crystal and touches it.
return function()
    local hero, crystal = world:find("hero"), world:find("crystal")
    if store.touched then pass("crystal touched after " .. math.floor(time.now) .. " s") end
    local goal = if hero.pos.z > 13 then v3(0, 0, 11.5) else crystal.pos
    if vector.magnitude(flat(hero.pos - crystal.pos)) < 2.2 then return { use = math.floor(time.now * 2) % 2 == 0 } end
    -- Input is relative to the camera
    local d, ahead = vector.normalize(flat(goal - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = hero.pos.z > 13 }
end
