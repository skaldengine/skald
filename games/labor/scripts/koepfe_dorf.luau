-- Belongs to scenes/koepfe_dorf.toml. The people need no script: this one only brings them in, turns the clock and the
-- weather, and lets the wanderer steal. What happened stands in `store.village` for the bot.
local ai = require("skald/ai")
local health = require("skald/health")
local hero = world:find("hero")
local COATS = { "ki_gruen", "ki_braun", "ki_pelz", "ki_blau" }
local folk = {}
store.village = { talks = 0, crimes = 0, pardons = 0, people = 0 }

local function note(what, n)
    local v = store.village
    v[what] = if n == nil then (v[what] or 0) + 1 else n
    store.village = v
end
-- So viele Leute sollen es sein. Zum Messen: crowd(200)
function crowd(n)
    for k = #folk + 1, n do
        local coat = COATS[k % #COATS + 1]
        folk[k] = world:spawn({
            name = "villager" .. k,
            character = "ki_leute",
            pos = nav:random(v3(0, 0, 3), 12) or v3(0, 0, 5),
            rot = { rand(0, 360), 0, 0 },
            paint = { ki_w_cloak = coat, ki_w_scarf = coat },
            parts = { mind = { is = if k % 2 == 0 then "koepfe_dorf" else "koepfe_dorf_spaet" } },
        })
    end
    note("people", #folk)
end
-- Bei wie vielen stimmt das?
local function count(test)
    local n = 0
    for _, e in folk do
        local me = ai.of(e)
        if me and test(me) then n += 1 end
    end
    return n
end
local function at(kind)
    return function(me) return me.at_spot ~= nil and me.at_spot.kind == kind end
end

function start()
    ai.spots.hour, ai.spots.day = 9, 360
    crowd(30)
    go(function()
        wait(35)
        note("work", count(at("work")))
        -- Mittag: Die einen essen noch, die anderen schon
        wait_for(function() return ai.spots.hour > 13.4 end, 60)
        note("eat", count(at("eat")))
        world.weather:set("rain", 3)
        wait(35)
        note("dry", count(function(me) return me.at_spot ~= nil and ai.spots.roofed(me.at_spot) end))
        world.weather:set("fair", 3)
        wait(8)
        -- Vor den Augen der Wache
        hero:go_to(v3(3.5, 0, 2), { speed = 1.6, near = 0.2 })
        wait_for(function() return store.village.crimes > 0 end, 25)
        wait(12)
        note("hurt", health.of(hero).hp < 2000)
        note("fled", count(function(me) return me:doing() == "flee" end))
        ai.pardon(hero)
        wait(1)
        hero:go_to(v3(9.5, 0, 6), { speed = 1.6 })
        -- Um diese Zeit gilt für jeden schon die Nacht. Wer noch redet oder arbeitet, hört erst damit auf
        ai.spots.hour = 22.9
        wait(55)
        note("sleep", count(at("sleep")))
        note("done", true)
    end)
end
on("ai:talk", function() note("talks") end)
on("ai:crime", function(ev)
    note("crimes")
    note("what", ev.what)
end)
on("ai:pardon", function() note("pardons") end)
