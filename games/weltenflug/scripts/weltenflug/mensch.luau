-- Weltenflug, ein Mensch: Kleidung, Haltung, was er trägt, und wie er seines Weges geht.
local crowd = require("skald/crowd")
local M = {}
local mit = {} -- Laternen: { laterne, träger }

-- farben: Umhang, Kittel, Schal
local n = 0

function M.neu(x, z, yaw, farben, haltung, groesse)
    n += 1
    local e = world:spawn({
        name = "mensch_" .. n,
        character = "leute",
        pos = { x, 0, z },
        ground = true,
        rot = { yaw or 0, 0, 0 },
        scale = groesse or rand(0.93, 1.05),
        snow = 0.35,
        glow = 1,
        tags = { "mensch" },
        paint = { w_cloak = "m_" .. farben[1], w_tunic = "k_" .. farben[2], w_scarf = "s_" .. farben[3] },
    })
    e:base(haltung or "stand")
    if haltung == "laterne" then
        local l = world:spawn({
            model = "handlaterne",
            glow = 1,
            snow = 0,
            light = {
                pos = { 0, -0.32, 0 },
                color = { 1, 0.47, 0.16 },
                power = 2.6,
                radius = 0.12,
                range = 8,
                flicker = 0.12,
            },
        })
        table.insert(mit, { l, e })
    elseif haltung == "tragen" then
        world:spawn({ model = "buendel", scale = 1 }):attach(e, "chest", v3(0, -0.16, -0.17), v3(180, 0, 0))
    elseif haltung == "stock" then
        world:spawn({ model = "stab" }):attach(e, "hand", v3(), v3(0, 0, -90))
    end
    return e
end

-- Auf einen Weg schicken. start = Anteil 0 … 1, o wie bei crowd.walk
function M.weg(e, punkte, start, o)
    o = o or {}
    o.punkte, o.start = punkte, start
    o.speed = o.speed or rand(1.05, 1.45)
    return crowd.walk(e, o)
end

function M.tick()
    -- Laternen hängen unter der Faust und pendeln beim Gehen
    for _, m in mit do
        local l, e = m[1], m[2]
        l.pos = e:bone("hand_r") + e.forward * 0.05 - UP * 0.03
        local s = math.min(vector.magnitude(e.vel), 1.5)
        l:rotate(e.yaw, math.sin(time.now * 5.6 + e.id) * 7 * s, math.sin(time.now * 2.8 + e.id) * 5 * s)
    end
end

return M
