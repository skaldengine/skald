-- scene: picture
-- time: 90
-- Bot for `skald test`: out of the cave, through the dialogue. The moods have to follow.
local WAY = { v3(1.4, 0, 47), v3(-1.6, 0, 41), v3(-1.9, 0, 32), v3(-2.2, 0, 24) }
local at, cave, night = 1, false, false
return function()
    local hero, messenger = world:find("hero"), world:find("messenger")
    local warm = world:env_here("grade").temperature
    if hero.pos.z > 44 and time.now > 0.5 then
        if math.abs(warm - 6100) > 1 then fail("the cave does not have its mood: " .. warm) end
        cave = true
    end
    if not store.talk and cam.pos.z < 29.5 and math.abs(warm - 6700) > 1 then
        fail("the mood of the cave does not end outside: " .. warm)
    end
    local dark = world.mood_name == "picture_night" and world:env_here("grade").lut == "moonfilm"
    if store.talk == 1 and dark then night = true end
    if store.talk == 2 and world.mood_name == "" and math.abs(warm - 6700) < 1 then
        if cave and night then
            pass("cave, day and night had their moods")
        else
            fail("a mood was missing: cave " .. tostring(cave) .. ", night " .. tostring(night))
        end
    end
    if store.talk then return {} end
    local goal = WAY[at] or messenger.pos
    if WAY[at] and dist(flat(hero.pos), goal) < 0.8 then at += 1 end
    local d, ahead = vector.normalize(flat(goal - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
