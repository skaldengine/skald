-- Belongs to scenes/koepfe_boss.toml. Both fight from their files in minds/. This script only gives the drink its
-- effect, tells the boss about it and writes down what happened, for the bot.
local ai = require("skald/ai")
local warden = world:find("warden")
store.boss = { tells = 0, short = 9, blows = {} }

local function count(what, n)
    local b = store.boss
    b[what] = (b[what] or 0) + (n or 1)
    store.boss = b
end

on("drink", function(ev)
    ev.me.f:heal(40)
    ai.notice(ev.who, "heal")
    count("drinks")
end)
on("ai:tell", function(ev)
    local b = store.boss
    b.tells += 1
    b.short = math.min(b.short, ev.secs or 0)
    b.blows[ev.attack] = (b.blows[ev.attack] or 0) + 1
    store.boss = b
end)
on("ai:phase", function(ev)
    local b = store.boss
    b.phase = ev.phase
    store.boss = b
    cam:shake(0.4)
end)

-- Worauf er geantwortet hat, steht in seinem Gedächtnis
local noted = 0
function tick()
    local me = ai.of(warden)
    if not me then return end
    for _, h in me.log do
        if h.kind == "react" and h.t > noted then
            noted = h.t
            count(h.name)
        end
    end
end
