-- Belongs to scenes/koepfe_leben.toml. The people need no script: this one plays the thief, moves the camera away and
-- puts the clock forward. What happened stands in `store.life` for the bot.
local ai = require("skald/ai")
local hero = world:find("hero")
local FOLK = { "ada", "bo", "cy", "eli", "dala" }
store.life = { greets = 0, refusals = 0, reports = 0, crimes = 0 }

local function note(what, n)
    local v = store.life
    v[what] = if n == nil then (v[what] or 0) + 1 else n
    store.life = v
end
-- Bei wie vielen stimmt das?
local function count(test)
    local n = 0
    for _, name in FOLK do
        local me = ai.of(world:find(name))
        if me and test(me) then n += 1 end
    end
    return n
end
local function at(kind)
    return function(me) return me.at_spot ~= nil and me.at_spot.kind == kind end
end
local function till(what, n, secs)
    wait_for(function() return store.life[what] >= n end, secs)
end
local function places()
    local out = {}
    for _, name in FOLK do
        out[name] = world:find(name).pos
    end
    return out
end
local CART, AWAY = v3(5, 0, -4.7), v3(1, 0, 4)

function start()
    go(function()
        -- Der Laden macht um acht auf
        wait_for(function() return ai.spots.hour > 8.7 end, 60)
        note("work", count(at("work")))
        note("tool", ai.of(world:find("ada")).tool ~= nil)
        hero:go_to(CART, { speed = 1.8, near = 0.3 })
        till("greets", 1, 30)
        wait(2)
        -- Das Brot liegt neben Ada. Bis sie bei der Wache ist, weiß es sonst niemand
        hero:go_to(v3(9.7, 0, 7.9), { speed = 1.8, near = 0.2 })
        till("reports", 1, 30)
        note("early", store.life.crimes)
        till("crimes", 1, 30)
        wait(3)
        note("fine", ai.fine(hero, "village"))
        -- Niemand sucht ihn mehr, aber vergessen ist es nicht
        ai.pardon(hero)
        hero:go_to(CART, { speed = 1.8, near = 0.3 })
        till("refusals", 1, 60)
        hero:go_to(AWAY, { speed = 1.8, near = 0.3 })
        wait(8)
        ai.settle(hero, "village")
        local before = store.life.greets
        hero:go_to(CART, { speed = 1.8, near = 0.3 })
        till("greets", before + 1, 60)
        note("forgiven", store.life.greets > before)
        hero:go_to(AWAY, { speed = 1.8, near = 0.3 })
        wait_for(function() return ai.spots.hour > 13.2 end, 60)
        note("eat", count(at("eat")))

        -- Die Kamera geht fort, und es wird Abend
        local pos, target = camera.pos, camera.target
        camera.pos, camera.target = v3(0, 13, 180), v3(0, 0, 150)
        camera:cut()
        wait_for(function() return ai.load().only_computed >= #FOLK end, 30)
        note("far", ai.load().only_computed)
        ai.spots.hour = 21.6
        wait(3)
        note("evening", count(function(me) return me.trip ~= nil and me.trip.kind == "talk" and me.trip.there end))
        -- Zwei Stunden vor Mitternacht gehen sie heim, und einige sind noch unterwegs, wenn sie zurückkommt
        wait_for(function() return ai.spots.hour > 22.3 end, 30)
        local was = places()
        camera.pos, camera.target = pos, target
        camera:cut()
        wait(0.4)
        local jump = 0
        for name, p in places() do
            jump = math.max(jump, dist(flat(p), flat(was[name])))
        end
        note("jump", jump)
        note("awake", ai.load().only_computed)
        wait(45)
        note("home", count(function(me) return me.hidden == true and not world:find(me.e.name).visible end))
        -- Und am nächsten Morgen ist jeder wieder bei der Arbeit
        ai.skip_to(9)
        wait(3)
        note("morning", count(function(me) return me.e.visible and me.at_spot ~= nil end))
        note("date", ai.spots.date)
        note("done", true)
    end)
end
on("ai:greet", function(ev)
    if ev.who.name == "dala" then note("greets") end
end)
on("ai:refuse", function() note("refusals") end)
on("ai:report", function() note("reports") end)
on("ai:crime", function() note("crimes") end)
