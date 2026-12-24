-- Belongs to scenes/koepfe_trupp.toml. The squad needs no script: this one plays the stranger, who stands there, runs
-- and vanishes, and comes back to strike three of them down. What they called stands in `store.troop` for the bot.
local ai = require("skald/ai")
local combat = require("skald/combat")
local stranger = world:find("stranger")
local above = {}
store.troop = { act = "fight", said = {}, broken = 0 }

local function act(name)
    local t = store.troop
    t.act = name
    store.troop = t
end
local function said(what) return store.troop.said[what] or 0 end
local function seen(yes)
    local n = if yes then 1 else 0
    stranger:profile({ team = "strangers", visible = n, noise = n })
end
local function strike(name)
    local e = world:find(name)
    local me = ai.of(e)
    if not me or not me.f then return end
    combat.damage(me.f, nil, { damage = 999, stop = 0, shake = 0 }, e.pos + UP, dir_of(e.yaw) * -1)
end

function start()
    seen(true)
    for k = 1, 3 do
        local e = world:find("bow" .. k)
        world:spawn({ model = "ki_bogen", pos = e.pos }):attach(e, "hand_links", v3(0, 0, 0))
    end
    go(function()
        -- Bis die Flanke stand und die Schützen vorgerückt sind
        wait(12)
        wait_for(function() return said("now") > 0 and said("in place") >= 3 end, 45)
        wait(2)
        act("search")
        stranger:go_to(v3(13, 0, 10), { speed = 6, near = 0.4, yaw = 90 })
        wait(0.7)
        seen(false)
        wait(12)
        wait_for(function() return said("clear") >= 2 end, 20)
        -- Er ist wieder da, und nun sind es nur noch drei
        seen(true)
        world:find("bow1"):tell(stranger, stranger.pos, 1)
        wait(4)
        act("withdraw")
        for k = 1, 3 do
            strike("blade" .. k)
            wait(0.3)
        end
        wait(18)
        act("done")
    end)
end

on("ai:say", function(ev)
    local t = store.troop
    t.said[ev.what] = (t.said[ev.what] or 0) + 1
    store.troop = t
    above[ev.who.id] = { e = ev.who, text = ev.what, till = time.now + 1.6 }
end)
on("ai:broken", function()
    local t = store.troop
    t.broken += 1
    store.troop = t
end)

function draw()
    for id, s in above do
        if time.now > s.till or not s.e.alive then
            above[id] = nil
            continue
        end
        local x, y, visible = ui:project(s.e.pos + UP * 2.15)
        if visible then ui:text(x, y, s.text, { size = 24, align = 0.5 }) end
    end
end
