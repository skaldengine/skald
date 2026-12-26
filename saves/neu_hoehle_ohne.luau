-- scene: hoehle
-- time: 30
local save = require("skald/save")
local t = 0
return function(dt)
    t += dt
    if t < 1 then return {} end
    if not store._probe then
        save.write("bot", { picture = false })
        local data = require("alt_hoehle")
        if "ohne" == "mit" then data = require("migrate")[2](data) or data end
        _saves.load("bot", data)
        return {}
    end
    local p = (spiel or hoehle)().h.e.pos
    local q = v3(store._probe[1], store._probe[2], store._probe[3])
    local text = string.format("restored %s, der Held steht %.2f m neben dem alten Ort", tostring(world.restored ~= nil and world.restored ~= false), dist(flat(p), flat(q)))
    if dist(flat(p), flat(q)) < 1 then pass(text) else fail(text) end
    return {}
end
