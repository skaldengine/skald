-- Belongs to scenes/koepfe_begleiter.toml. Plays the part of the player: tells the two companions to wait, to come and
-- whom to attack, and lets one of them fall. What happened stands in `store.mates` for the bot.
local ai = require("skald/ai")
local combat = require("skald/combat")
local lead = world:find("wanderer")
store.mates = { down = 0, up = 0, fallen = 0, aside = 0, left = 0, behind = 0 }

local function count(what, n)
    local m = store.mates
    m[what] = (m[what] or 0) + (n or 1)
    store.mates = m
end
local function raider(k, x, z)
    world:spawn({
        name = "raider" .. k,
        character = "ki_schwert",
        pos = v3(x, 0, z),
        rot = { 90, 0, 0 },
        parts = { mind = { is = "koepfe_raeuber", route = { { x, 0, z }, { 4, 0, 0 } } } },
    })
end

function start()
    local runa = world:find("runa")
    world:spawn({ model = "ki_bogen", pos = runa.pos }):attach(runa, "hand_links", v3(0, 0, 0))
    go(function()
        wait(16)
        ai.order(ai.company(lead), "wait")
        wait(9)
        -- Wer wartet, bleibt zurück
        for _, me in ai.company(lead) do
            if me:doing() == "wait" or me:doing() == "step aside" then count("waited") end
        end
        ai.order(ai.company(lead), "follow")
        wait(12)
        local f = ai.of(runa).f
        combat.damage(f, nil, { damage = 999, stop = 0, shake = 0 }, runa.pos + v3(1, 1, 0), v3(-1, 0, 0))
        wait_for(function() return store.mates.up > 0 end, 30)
        wait(3)
        raider(1, 13, 3)
        raider(2, 13, -5)
        wait(0.5)
        ai.order("tjark", "attack", world:find("raider1"))
    end)
end
on("ai:down", function() count("down") end)
on("ai:up", function(ev) count(if ev.by == lead then "up_by_lead" else "up_by_mate") count("up") end)
on("death", function(ev) count(if ev.f.team == "raiders" then "fallen" else "lost") end)

-- Wie weit bleiben sie zurück, solange nichts los ist?
local slow, was = 0, {}
function tick(dt)
    local m = store.mates
    for _, me in ai.company(lead) do
        local doing = me:doing()
        if doing == "step aside" and was[me] ~= doing then count("aside") end
        was[me] = doing
        if doing == "follow" then slow = if dist(me.e.pos, lead.pos) > 9 then slow + dt else 0 end
    end
    if slow > m.behind then
        m = store.mates
        m.behind = slow
        store.mates = m
    end
end
