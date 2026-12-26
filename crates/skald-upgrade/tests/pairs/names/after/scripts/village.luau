local gate, well = world:find("yard/gate"), world:find("well")
on("hurt", function(ev)
    local h = ev.by and ev.by:get("hurt")
    if h and h.time > 5 and not (ev.by and ev.by:get("door")) then print(h.near) end
    if ev.who:get("door").open then return end
end)
on("entered", function(ev)
    if ev.path == "mill/gate" or ev.name == "menu/start" then print(ev.name) end
    print((ev.path or ev.name):match("^[^/]+"), ev.by.path:match("[^/]+$"))
end)
