-- Belongs to scenes/koepfe.toml. The minds need no script: this one only hands out bows, walks the player to the stall
-- and lets the wolves in.
local ai = require("skald/ai")
local hero = world:find("hero")

function start()
    ai.spots.hour = 10
    for _, name in { "eirik", "raider3" } do
        local e = world:find(name)
        world:spawn({ model = "ki_bogen", pos = e.pos }):attach(e, "hand_links", v3(0, 0, 0))
    end
    go(function()
        wait(4)
        hero:go_to(v3(-10, 0, 6.7), { speed = 1.6, near = 0.3, yaw = 180 })
    end)
end

-- Vier Wölfe von Süden, jeder mit seinem Kopf als Bauteil
on("wolves", function()
    for i = 1, 4 do
        world:spawn({
            name = "wolf" .. i,
            character = "vierbeiner_wolf",
            pos = v3(-3 + i * 1.6, 0, -12),
            rot = { 180, 0, 0 },
            parts = { mind = { is = "koepfe_wolf", home = { 0, 0, -11 } } },
        })
    end
end)

on("ai:greet", function(ev)
    store.greeted = ev.line
    ev.who:play("winken", { fade = 0.3 })
end)
on("ai:say", function(ev) store.said = (store.said or "") .. ev.who.name .. ": " .. ev.what .. "\n" end)
