-- Weltenflug, was oben fliegt: Raben über Turm und Burg, der weiße Drache.
local creature, cutscene = require("skald/creature"), require("skald/cutscene")
local H = {}
local raben, drache = {}, nil

function H.start()
    for i = 1, 14 do
        local burg = i > 6
        table.insert(raben, {
            e = world:spawn({ model = "rabe", scale = 1.5, snow = 0, wind = false }),
            m = if burg then v3(-20, 84, -170) else v3(-46, 33, 44),
            r = rand(9, 26),
            h = rand(-6, 8),
            w = rand(0.22, 0.4),
            p = rand(0, 6.28),
            f = rand(5, 8),
        })
    end
    -- Der weiße Drache: seine Bahn steht beim Flug und läuft mit dessen Uhr
    local bahn = {}
    for i, k in data("cutscenes/flug").path.drache do
        bahn[i] = { k[1], v3(k[2], k[3], k[4]) }
    end
    drache = creature.fly(
        world:spawn({ name = "drache", character = "drache", pos = { 70, 62, 290 }, snow = 0, glow = 1 }),
        {
            keys = bahn,
            wave = 1.7,
            turns = 2.1,
            length = 46,
            legs = { "leg_fl", "leg_fr", "leg_hl", "leg_hr" },
            jaw = "jaw",
        }
    )
end

local function drache_fliegt(dt)
    local t = cutscene.clock
    drache.t = t - dt
    creature.update(dt)
    -- Er ruft einmal aus der Ferne und einmal ganz nah
    for _, r in { { 2.1, 0.35 }, { 77.2, 0.9 } } do
        if t >= r[1] and t - dt < r[1] then audio:play("bruellen", { vol = r[2], pitch = 0.64 }) end
    end
end

local function raben_kreisen()
    for _, r in raben do
        local a = r.p + time.now * r.w
        local at = function(a) return r.m + v3(math.cos(a) * r.r, r.h + math.sin(a * 2.3) * 1.5, math.sin(a) * r.r) end
        local p, q = at(a), at(a + 0.02)
        r.e.pos = p
        r.e:rotate(yaw_to(p, q), math.sin(time.now * r.f) * 6, -24 + math.sin(time.now * r.f) * 9)
    end
end

function H.tick(dt)
    if drache then drache_fliegt(dt) end
    raben_kreisen()
end

return H
