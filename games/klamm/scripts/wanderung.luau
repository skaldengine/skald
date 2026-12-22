-- Der Film ohne Spieler: skald --game klamm film --eval "film()" oder im dev-Modus skald eval "film()"
-- Ein Wanderer geht den alten Steinweg hinauf zum Standbild, der Drache kommt aus den Karstnadeln herab.
local crowd, story, creature = require("skald/crowd"), require("skald/story"), require("skald/creature")
local wanderer, laterne, drache, raben = nil, nil, nil, {}

-- Der Weg verläuft links neben dem Fluss, wie in art/klamm.py
local function fluss_x(z)
    local k = clamp((z + 30) / 22, 0, 1)
    return (5.2 * math.sin((z + 12) * 0.047) + 1.6 * math.sin(z * 0.13 + 1)) * k * k * (3 - 2 * k)
end

local function breite(z) return 7.6 + 1.5 * math.sin(z * 0.09 + 2) + 1.1 * math.sin(z * 0.21) end
local function weg_x(z) return fluss_x(z) - breite(z) / 2 - 3.6 - 0.9 * math.sin(z * 0.11 + 0.6) end

local function auf_los()
    for _, e in world:all("lebt") do
        e:remove()
    end
    crowd.list, creature.list, raben = {}, {}, {}
    wanderer = world:spawn({
        name = "wanderer",
        character = "leute",
        pos = { weg_x(17), 0, 17 },
        ground = true,
        tags = { "lebt" },
        paint = { w_cloak = "m_rot", w_tunic = "k_dunkel", w_scarf = "s_ocker" },
    })
    wanderer:base("laterne")
    laterne = world:spawn({
        model = "handlaterne",
        glow = 1,
        tags = { "lebt" },
        light = {
            pos = { 0, -0.32, 0 },
            color = { 1, 0.47, 0.16 },
            power = 3,
            radius = 0.12,
            range = 8,
            flicker = 0.12,
        },
    })
    local p = {}
    for z = 17, -19, -3 do
        p[#p + 1] = v3(weg_x(z), 0, z)
    end
    crowd.walk(wanderer, {
        punkte = p,
        speed = 1.35,
        start = 0,
        side = 0.2,
        ende = function(w)
            crowd.drop(w.e)
            w.e:look(v3(-0.6, 13, -36))
        end,
    })
    -- Seine Bahn steht beim Flug und läuft mit dessen Uhr
    local bahn = {}
    for i, k in data("cutscenes/flug").path.drache do
        bahn[i] = { k[1], v3(k[2], k[3], k[4]) }
    end
    drache = creature.fly(
        world:spawn({ name = "drache", character = "drache", pos = { 0, 120, -300 }, glow = 1, tags = { "lebt" } }),
        {
            keys = bahn,
            t = 0,
            wave = 1.5,
            turns = 2.0,
            length = 46,
            legs = { "leg_fl", "leg_fr", "leg_hl", "leg_hr" },
            jaw = "jaw",
        }
    )
    for i = 1, 9 do
        raben[i] = {
            e = world:spawn({ model = "rabe", scale = 1.4, wind = false, tags = { "lebt" } }),
            m = if i < 5 then v3(-4, 30, -30) else v3(20, 62, -120),
            r = rand(9, 24),
            h = rand(-4, 7),
            w = rand(0.24, 0.42),
            p = rand(0, 6.28),
            f = rand(5, 8),
        }
    end
end

local M = {}
M.fluss_x, M.breite, M.weg_x = fluss_x, breite, weg_x

function M.start(still)
    world.fade = 0
    if still then
        auf_los()
        world.fade = 1
        return
    end
    audio:loop("fall_links", "fall", 0.55, 1, { pos = v3(-11.6, 3, -44), range = 90 })
    audio:loop("fall_rechts", "fall", 0.9, 1, { pos = v3(10.2, 3, -48), range = 100 })
    while true do
        auf_los()
        go(function() fade_to(1, 1.5) end)
        story.play("flug")
        fade_to(0, 1.2)
    end
end

function M.tick(dt)
    crowd.update(dt)
    -- Der Bach klingt von der Stelle, die der Kamera am nächsten liegt
    local z = clamp(cam.pos.z, -16, 90)
    audio:loop("bach", "bach", 0.5, 0.2, { pos = v3(fluss_x(z), -1, z), range = 30 })
    if drache then
        creature.update(dt)
        -- Der Luftzug zieht eine Spur über das Wasser
        for _, b in { "leg_fl_0", "leg_hr_0" } do
            local p = drache.e:bone(b)
            local w = p and world:water(p.x, p.z)
            if w and p.y - w.y < 11 then
                world:ripple(p + v3(rand(-1.5, 1.5), 0, rand(-1, 1)), rand(0.3, 0.8), rand(0.3, 0.9))
            end
        end
    end
    for _, r in raben do
        local a = r.p + time.now * r.w
        local at = function(q) return r.m + v3(math.cos(q) * r.r, r.h + math.sin(q * 2.3) * 1.5, math.sin(q) * r.r) end
        r.e.pos = at(a)
        r.e:rotate(yaw_to(at(a), at(a + 0.02)), math.sin(time.now * r.f) * 6, -24 + math.sin(time.now * r.f) * 9)
    end
    if laterne then
        laterne.pos = wanderer:bone("hand_r") + wanderer.forward * 0.05 - UP * 0.03
        local s = math.min(vector.magnitude(wanderer.vel), 1.5)
        laterne:rotate(wanderer.yaw, math.sin(time.now * 5.6) * 7 * s, math.sin(time.now * 2.8) * 5 * s)
    end
end

function M.draw() story.draw() end
return M
