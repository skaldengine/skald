-- scene: door
-- time: 40
-- Bot for `skald test`: opens the door by standing on the pallet, collects the lanterns behind it and reaches the goal.
local score = require("skald/score")
local hero, door = world:find("hero"), world:find("door")
local way = { v3(0, 0, 2.6), v3(0, 0, -2.0), v3(-0.8, 0, -3.4), v3(0.8, 0, -4.8), v3(0, 0, -6) }
local k, through = 1, false

on("entered", function(ev) through = through or ev.name == "goal" end)

return function()
    local part = door:get("door")
    if k == 1 and part.open and part.k < 1 then return {} end
    if dist(flat(hero.pos), way[k]) < 0.35 and (k > 1 or part.k == 1) then
        if k == #way then
            if score.get("lanterns") ~= 3 then fail(`{score.get("lanterns")} of 3 lanterns collected`) end
            if not through then fail("nobody was seen at the goal") end
            pass(`the door opened, 3 lanterns collected after {math.floor(time.now)} s`)
        end
        k = math.min(k + 1, #way)
    end
    local d, ahead = vector.normalize(flat(way[k] - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
