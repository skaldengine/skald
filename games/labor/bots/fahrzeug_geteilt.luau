-- scene: fahrzeug
-- time: 60
-- Bot for `skald test`: four people race at one screen. Every camera has to stay with its own car, and all have to get
-- away from the grid.
local race = require("skald/race")
local begun = false
return function()
    if not begun then
        begun = true
        share(4)
        return {}
    end
    if race.state ~= "racing" or race.clock < 3 then return {} end
    if #race.players ~= 4 or cam.views ~= 4 then fail(`{#race.players} people and {cam.views} pictures, not 4`) end
    for i, e in race.players do
        local away = vector.magnitude(cam:view(i).pos - e.car.pos)
        if away > 16 then fail(`camera {i} is {away} m away from the car it belongs to`) end
    end
    if race.clock < 20 then return {} end
    for _, e in race.players do
        if e.car.total < 200 then fail(`{e.name} has driven only {e.car.total} m in 20 s`) end
    end
    pass("four people drive at one screen")
end
