-- Weltenflug: Die Kamera fliegt durchs Tal, im Dorf laufen die Leute ihrer Wege.
local crowd, story, camera, creature = require("skald/crowd"), require("skald/story"), require("skald/camera"), require("skald/creature")
local P = function(t) local o = {}; for i, p in t do o[i] = v3(p[1], 0, p[2]) end; return o end
local WEG = P({ { 60, 104 }, { 57, 78 }, { 48, 58.5 }, { 41, 55 }, { 31.7, 55 }, { 22, 55 }, { 12, 50 }, { 3, 39 }, { -3, 24 }, { -3.5, 14 }, { -0.5, 7 }, { -2, -6 }, { -2, -16 }, { 3, -40 }, { 3, -62 }, { 0.5, -74 } })
local GASSE = P({ { -1.5, 3 }, { -8.6, 11.6 }, { -14, 10.6 }, { -22, 8.6 }, { -31, 11 }, { -39, 19 } })
local STEG = P({ { -3, 14.5 }, { 0, 6 }, { 4.6, -2 }, { 11, -3 }, { 15.5, -4 } })
local HOF = P({ { -3, -4 }, { -8, -8 }, { -8, -14 }, { -3.5, -17 } })
local RUND = P({ { -4, 1.6 }, { -9.2, 5.4 }, { -9.0, 11.8 }, { -3.6, 14.6 }, { 0.9, 10.8 }, { 0.6, 4.6 } })
local TEMPEL = P({ { 8.6, -100 }, { 5.6, -92.6 }, { 0, -90.6 }, { -5.8, -93 }, { -8.8, -100 }, { -6.0, -107 }, { 0, -109.4 }, { 6.2, -106.6 } })
local mit = {}          -- was jemand trägt

-- farben: Umhang, Kittel, Schal
local n = 0
local function mensch(x, z, yaw, farben, haltung, groesse)
    n += 1
    local e = world:spawn({ name = "mensch_" .. n, character = "leute", pos = { x, 0, z }, ground = true, rot = { yaw or 0, 0, 0 }, scale = groesse or rand(0.93, 1.05), snow = 0.35, glow = 1, tags = { "mensch" },
        paint = { w_cloak = "m_" .. farben[1], w_tunic = "k_" .. farben[2], w_scarf = "s_" .. farben[3] } })
    e:base(haltung or "stand")
    if haltung == "laterne" then
        local l = world:spawn({ model = "handlaterne", glow = 1, snow = 0, light = { pos = { 0, -0.32, 0 }, color = { 1, 0.47, 0.16 }, power = 2.6, radius = 0.12, range = 8, flicker = 0.12 } })
        table.insert(mit, { l, e })
    elseif haltung == "tragen" then
        world:spawn({ model = "buendel", scale = 1 }):attach(e, "chest", v3(0, -0.16, -0.17), v3(180, 0, 0))
    elseif haltung == "stock" then
        world:spawn({ model = "stab" }):attach(e, "hand", v3(), v3(0, 0, -90))
    end
    return e
end
local function weg(e, punkte, start, o)
    o = o or {}; o.punkte, o.start = punkte, start; o.speed = o.speed or rand(1.05, 1.45)
    return crowd.walk(e, o)
end

function start()
    world.fade = 0
    -- Unterwegs auf der Straße
    weg(mensch(0, 0, 0, { "rot", "braun", "ocker" }, "laterne"), WEG, 0.02)
    weg(mensch(0, 0, 0, { "blau", "weiss", "rot" }), WEG, 0.08, { side = -0.5 })
    weg(mensch(0, 0, 0, { "gruen", "braun", "weiss" }, "tragen"), WEG, 0.25, { speed = 1.0, dir = -1 })
    weg(mensch(0, 0, 0, { "ocker", "dunkel", "blau" }, "stock"), WEG, 0.31, { speed = 0.95 })
    weg(mensch(0, 0, 0, { "lila", "ocker", "weiss" }), WEG, 0.44, { dir = -1 })
    weg(mensch(0, 0, 0, { "dunkel", "rot", "ocker" }, "laterne"), WEG, 0.52)
    weg(mensch(0, 0, 0, { "rot", "gruen", "blau" }, "tragen"), WEG, 0.62, { dir = -1 })
    weg(mensch(0, 0, 0, { "weiss", "blau", "rot" }), WEG, 0.68)
    weg(mensch(0, 0, 0, { "braun", "ocker", "gruen" }, "laterne"), WEG, 0.90, { dir = -1 })
    weg(mensch(0, 0, 0, { "blau", "dunkel", "ocker" }, "stock"), WEG, 0.80, { speed = 0.9 })
    -- Gasse und Steg
    weg(mensch(0, 0, 0, { "gruen", "ocker", "rot" }), GASSE, 0.15, { halt = { [6] = { secs = 5, clip = "winken" } } })
    weg(mensch(0, 0, 0, { "rot", "weiss", "dunkel" }, "tragen"), GASSE, 0.55, { dir = -1, speed = 1.0 })
    weg(mensch(0, 0, 0, { "lila", "braun", "ocker" }, "laterne"), GASSE, 0.8)
    weg(mensch(0, 0, 0, { "ocker", "blau", "weiss" }), STEG, 0.5, { halt = { [5] = { secs = 6 } } })
    weg(mensch(0, 0, 0, { "dunkel", "braun", "rot" }, "tragen"), STEG, 0.9, { dir = -1, speed = 1.05 })
    weg(mensch(0, 0, 0, { "blau", "rot", "weiss" }), HOF, 0.3, { ring = true })
    -- Kinder jagen sich um das Feuer
    weg(mensch(0, 0, 0, { "rot", "ocker", "blau" }, "stand", 0.62), RUND, 0.10, { ring = true, speed = 2.5, side = 0 })
    weg(mensch(0, 0, 0, { "gruen", "weiss", "ocker" }, "stand", 0.66), RUND, 0.20, { ring = true, speed = 2.4, side = 0.4 })
    weg(mensch(0, 0, 0, { "ocker", "lila", "rot" }, "stand", 0.58), RUND, 0.28, { ring = true, speed = 2.45, side = -0.2 })
    -- Am Feuer: drei sitzen, drei stehen und reden
    local feuer = world:find("feuer").pos
    for i, a in { 25, 150, 262 } do
        local r = math.rad(a)
        local p = feuer + v3(math.cos(r), 0, math.sin(r)) * 2.35
        local e = mensch(p.x, p.z, yaw_to(p, feuer), ({ { "braun", "gruen", "rot" }, { "blau", "ocker", "weiss" }, { "lila", "dunkel", "ocker" } })[i], "sitzen")
        e:look(feuer + UP * 0.6)
        e.solid = false
    end
    local runde = {}
    for i, a in { 78, 98, 205, 322 } do
        local r = math.rad(a)
        local p = feuer + v3(math.cos(r), 0, math.sin(r)) * 2.0
        runde[i] = mensch(p.x, p.z, yaw_to(p, feuer), ({ { "weiss", "rot", "blau" }, { "gruen", "braun", "ocker" }, { "dunkel", "weiss", "rot" }, { "rot", "blau", "ocker" } })[i], if i == 3 then "frieren" else "stand")
    end
    for a, b in { 2, 1 } do local p, q = runde[a].pos, runde[b].pos; runde[a]:teleport(p, yaw_to(p, q) + (if a == 1 then -28 else 28)); runde[a]:look(runde[b]) end
    -- Händler hinter ihren Ständen, Kundschaft davor
    for i, s in { "stand_0", "stand_1" } do
        local t = world:find(s)
        local vor = dir_of(t.yaw) * -1
        local h, k = t.pos - vor * 0.35, t.pos + vor * 1.75
        local a = mensch(h.x, h.z, yaw_to(h, k), { "ocker", "weiss", if i == 1 then "rot" else "blau" }, "frieren")
        local b = mensch(k.x + 0.3, k.z, yaw_to(k, h), { if i == 1 then "blau" else "gruen", "braun", "weiss" })
        a.solid = false; a:look(b); b:look(a)
        runde[#runde + 1] = b
    end
    local b = mensch(3.6, 15.4, 60, { "lila", "weiss", "gruen" }, "tragen")
    b:look(world:find("feuer"))
    -- Gesten reihum
    go(function()
        while true do
            for i, e in runde do
                e:play(if i == 3 or i == 4 then "waermen" else "reden", { fade = 0.35 })
                wait(rand(1.6, 3.2))
            end
        end
    end)

    -- Frostwächter ziehen ihre Runden im Tempel, einer watet weit hinten durch den Fluss
    for i, s in { 0.05, 0.55 } do
        local r = world:spawn({ name = "riese_" .. i, character = "waechter", pos = { 0, 7, -92 }, ground = true, scale = 1.05, snow = 0.5, glow = 1, tags = { "riese" } })
        weg(r, TEMPEL, s, { ring = true, speed = 1.5, side = 0 })
    end
    local g = world:spawn({ name = "koloss", character = "waechter", pos = { 30, 0, -40 }, ground = true, scale = 3.4, snow = 0.7, glow = 1.2, tags = { "riese" } })
    local fluss = {}
    for i = 0, 9 do local z = 26 - i * 22; fluss[i + 1] = v3(24 + 9 * math.sin(z * 0.028 + 0.6), 0, z) end
    weg(g, fluss, 0.18, { speed = 2.6, side = 0 })

    -- Rauch aus den Schornsteinen
    local kamin = { haus0 = v3(1.9, 6.9, -0.2), haus1 = v3(-1.3, 6.5, 0.1), haus2 = v3(-2.8, 8.4, 0.3) }
    for i = 0, 12 do
        local h = world:find("haus_" .. i)
        local o = kamin[string.match(tostring(h), "haus_%d+") and ({ [0] = "haus0", "haus1", "haus2", "haus1", "haus0", "haus1", "haus0", "haus1", "haus2", "haus1", "haus0", "haus1", "haus1" })[i]]
        local p = h.pos + h.right * o.x + h.forward * -o.z + UP * o.y
        fx:emitter({ kind = "staub", pos = p, rate = 5, vel = v3(0, 0.9, 0), spread = 0.25, size = 0.28, grow = 2.6, life = 6.5, drag = 0.25, wind = 0.5, color = { 0.55, 0.56, 0.60, 0.13 } })
    end
    fluegel = world:find("fluegel")
    -- Raben kreisen über Turm und Burg
    raben = {}
    for i = 1, 14 do
        local burg = i > 6
        table.insert(raben, { e = world:spawn({ model = "rabe", scale = 1.5, snow = 0, wind = false }), m = if burg then v3(-20, 84, -170) else v3(-46, 33, 44), r = rand(9, 26), h = rand(-6, 8), w = rand(0.22, 0.4), p = rand(0, 6.28), f = rand(5, 8) })
    end
    -- Der weiße Drache: seine Bahn steht beim Flug und läuft mit dessen Uhr
    local bahn = {}
    for i, k in data("cutscenes/flug").path.drache do bahn[i] = { k[1], v3(k[2], k[3], k[4]) } end
    drache = creature.fly(world:spawn({ name = "drache", character = "drache", pos = { 70, 62, 290 }, snow = 0, glow = 1 }), { keys = bahn, wave = 1.7, turns = 2.1, length = 46, legs = { "leg_fl", "leg_fr", "leg_hl", "leg_hr" }, jaw = "jaw" })
    audio:loop("wind", "wind", 0.5, 2)
    if store.standbild then world.fade = 1; return end
    go(function() fade_to(1, 1.8) end)
    while true do
        musik = not musik; audio:loop(if musik then "flug_a" else "flug_b", "musik_flug", 0.8, 0.3)
        story.play("flug")
        audio:loop(if musik then "flug_a" else "flug_b", "musik_flug", 0, 1)
        fade_to(0, 1.5)
        fade_to(1, 1.5)
    end
end

function tick(dt)
    crowd.update(dt)
    if drache then
        local t = camera.time or 0
        drache.t = t - dt; creature.update(dt)
        -- Er ruft einmal aus der Ferne und einmal ganz nah
        for _, r in { { 2.1, 0.35 }, { 77.2, 0.9 } } do
            if t >= r[1] and t - dt < r[1] then audio:play("bruellen", { vol = r[2], pitch = 0.64 }) end
        end
    end
    story.update(time.real_dt)
    for _, r in raben or {} do
        local a = r.p + time.now * r.w
        local at = function(a) return r.m + v3(math.cos(a) * r.r, r.h + math.sin(a * 2.3) * 1.5, math.sin(a) * r.r) end
        local p, q = at(a), at(a + 0.02)
        r.e.pos = p
        r.e:rotate(yaw_to(p, q), math.sin(time.now * r.f) * 6, -24 + math.sin(time.now * r.f) * 9)
    end
    -- Die Mühle dreht sich im Wind, mal schneller, mal langsamer
    if fluegel then fluegel:rotate(38, 0, time.now * 16 + math.sin(time.now * 0.21) * 22) end
    -- Laternen hängen unter der Faust und pendeln beim Gehen
    for _, m in mit do
        local l, e = m[1], m[2]
        l.pos = e:bone("hand_r") + e.forward * 0.05 - UP * 0.03
        local s = math.min(vector.magnitude(e.vel), 1.5)
        l:rotate(e.yaw, math.sin(time.now * 5.6 + e.id) * 7 * s, math.sin(time.now * 2.8 + e.id) * 5 * s)
    end
end
function draw()
    story.draw()
end
