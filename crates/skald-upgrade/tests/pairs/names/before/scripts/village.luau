local parts = require("skald/parts")

local gate, well = world:find("gate"), world:find("well")
on("hurt", function(ev)
    local h = parts.of(ev.by, "hurt")
    if h and h.t > 5 and not parts.of(ev.by, "door") then print(h.o.near) end
    if parts.of(ev.who, "door").on then return end
end)
on("entered", function(ev)
    if ev.name == "mill/gate" or ev.name == "menu/start" then print(ev.name) end
    print(ev.name:match("^[^/]+"), ev.by.name:match("[^/]+$"))
end)
