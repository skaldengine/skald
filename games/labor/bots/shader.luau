-- scene: shader
-- time: 40
-- Bot for `skald test`: the ice melts beside the hero, the ink comes with the key, the rest changes by itself.
local hero, ice, light, ash = world:find("hero"), world:find("ice"), world:find("light"), world:find("ash")
local fell, grew, burned, pressed = false, false, false, false

return function()
    fell = fell or (world:compute("ripples").drop or 0) > 0
    grew = grew or ((light:shade() or {}).grown or 0) > 0.95
    burned = burned or ((ash:shade() or {}).height or 9) < 0.5
    local melt, ink = (ice:shade() or {}).melt or 0, world:screen("ink")
    if time.now < 1 and (ink > 0 or melt > 0.2) then fail(`at first there is ink {ink} and melted ice {melt}`) end
    if time.now > 3 and not pressed then
        pressed = true
        return { use = true }
    end
    if time.now > 30 then fail(`melt {melt}, ink {ink}, drops {fell}, column {grew}, fire {burned}`) end
    if melt > 0.9 and ink == 1 and fell and grew and burned then pass("every shader got its values") end

    local way = flat(ice.pos + v3(1.2, 0, 1.4) - hero.pos)
    if vector.magnitude(way) < 0.4 then return {} end
    local d, ahead = vector.normalize(way), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
