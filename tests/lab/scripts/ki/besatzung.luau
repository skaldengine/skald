-- Die Besatzung: wer wo Dienst tut und wie er kämpft. Das Verhalten selbst kommt aus skald/ai.
local ai = require("skald/ai")
local M = { all = {} }

local BLAU = { ki_w_cloak = "ki_blau", ki_w_scarf = "ki_blau", ki_w_fur = "ki_pelz", ki_w_tunic = "ki_braun" }
local GRUEN = { ki_w_cloak = "ki_gruen", ki_w_scarf = "ki_gruen", ki_w_fur = "ki_pelz" }
local BRAUN = { ki_w_cloak = "ki_braun", ki_w_scarf = "ki_w_tunic" }

local SPEER = {
    { clip = "stoss1", damage = 15, poise = 12, reach = { 1.2, 2.7 }, turn = 300, stop = 0.05, shake = 0.3 },
    { clip = "stoss2", damage = 21, poise = 18, reach = { 1.0, 2.4 }, turn = 260, stop = 0.07, shake = 0.4 },
}
local SCHWERT = {
    { clip = "hieb1", damage = 13, poise = 10, reach = { 0.8, 1.9 }, turn = 300, stop = 0.05, shake = 0.25 },
    { clip = "hieb2", damage = 14, poise = 10, reach = { 0.8, 1.9 }, turn = 300, stop = 0.05, shake = 0.25 },
    { clip = "schwer", damage = 26, poise = 24, reach = { 1.2, 2.4 }, turn = 240, stop = 0.09, shake = 0.5 },
}
for _, h in SCHWERT do
    h.speed = 0.8
end
local BOGEN = {
    clip = "schuss",
    at = 1.36,
    damage = 14,
    poise = 14,
    speed = 36,
    range = { 7, 36 },
    every = { 1.8, 3.6 },
    sound = "treffer_held",
}

local function figur(name, art, p, yaw, farbe)
    local e = world:spawn({ name = name, character = art, pos = p, rot = { yaw, 0, 0 }, paint = farbe })
    e:play(if art == "ki_bogen" then "bogen" elseif art == "ki_speer" then "wache" else "stand", { start = rand(0, 1) })
    e:stop(0.2)
    return e
end
-- Helm auf den Kopf, Bogen in die linke Hand
local function dazu(e, modell, wo, off, rot)
    local h = world:spawn({ model = modell, pos = e.pos })
    h:attach(e, wo, off, rot)
    return h
end

local function wache(name, art, p, yaw, o)
    local e = figur(name, art, p, yaw, BLAU)
    dazu(e, "ki_helm", "head", v3(0, 0, 0))
    o.team, o.hp, o.poise, o.squad = "fort", o.hp or 60, 26, o.squad or "wache"
    o.attacks = if art == "ki_speer" then SPEER else SCHWERT
    o.speed = 4.3
    local me = ai.guard(e, o)
    me.stance = if art == "ki_speer" then "speer" else "kampf"
    me.rest_pose = if art == "ki_speer" then "wache" else "stand"
    table.insert(M.all, me)
    return me
end
local function schuetze(name, p, yaw, o)
    local e = figur(name, "ki_bogen", p, yaw, GRUEN)
    dazu(e, "ki_bogen", "hand_links", v3(0, 0, 0))
    dazu(e, "ki_koecher", "chest", v3(0.12, 0.05, 0.20), v3(0, 0, -22))
    o.team, o.hp, o.poise, o.squad = "fort", 40, 18, "wache"
    o.arrow, o.bow, o.post, o.yaw, o.stay = "ki_pfeil", BOGEN, p, yaw, true
    local me = ai.archer(e, o)
    table.insert(M.all, me)
    return me
end

function M.start()
    -- Im Hof
    wache("ulf", "ki_schwert", v3(-13, 0, 8.5), 90, {
        route = { v3(-13, 0, 8.5), v3(-3.5, 0, 8.2), v3(1.2, 0, 4.4),
            v3(-0.6, 0, -4.6), v3(-7, 0, -6), v3(-13.6, 0, -3) },
    })
    wache("grim", "ki_speer", v3(6, 0, -8), -90, {
        route = { v3(6, 0, -8), v3(-3, 0, -10.5), v3(5, 0, -13.4), v3(14.2, 0, -12.6), v3(14, 0, -9.4) },
        wait = 5,
    })
    -- Oben herum, die westliche Treppe hinauf und zurück
    wache("sven", "ki_schwert", v3(-17.8, 3.6, 8), 180, {
        route = {
            v3(-17.8, 3.6, 8),
            v3(-17.4, 3.6, 13.6),
            v3(-8, 3.6, 13.8),
            v3(8, 3.6, 13.8),
            v3(17.4, 3.6, 13.4),
            v3(17.8, 3.6, 2),
        },
    })
    wache("arn", "ki_speer", v3(-6, 3.6, -15.8), 90, {
        route = { v3(-16.8, 3.6, -14.8), v3(6, 3.6, -15.8), v3(17.4, 3.6, -15.4), v3(4, 0, -11.5) },
    })
    -- Vor dem Tor und zurück: dafür öffnet es sich
    wache("odd", "ki_speer", v3(0, 0, 33), 0, {
        route = { v3(0, 0, 33), v3(3.2, 0, 43), v3(-4, 0, 38), v3(0.4, 0, 31), v3(0, 0, 8) },
        wait = 2,
    })
    wache("bern", "ki_speer", v3(2.7, 0, 9.4), 200, { post = v3(2.7, 0, 9.4), yaw = 200 })
    schuetze("aki", v3(0.6, 3.6, 15.3), 180, {})
    schuetze("eirik", v3(17.3, 3.6, 15), 215, {})
    schuetze("leif", v3(17.2, 3.6, -17), 300, {})
    -- Wer nicht kämpft
    for i, n in { "tilda", "jorn", "maris" } do
        local e = figur(n, "ki_leute", v3(-8 + i * 2.2, 0, 6), i * 100, BRAUN)
        local me = ai.civilian(e, {
            team = "fort",
            plan = { { 0, if i == 1 then "work" elseif i == 2 then "sit" else "talk" }, { 23, "sit" } },
            safe = "hide",
            squad = "leute",
        })
        table.insert(M.all, me)
    end
    ai.spots.hour = 22
end

-- Im Kampf steht man anders da
on("ai:level", function(ev)
    local me = ev.me
    if me.stance then me.e:base(if ev.level == "combat" then me.stance else me.rest_pose) end
end)

-- Wie viele schlagen gerade zu, ob mit Marke oder ohne? Daran erkennt man, ob die Marken wirken
function M.attackers()
    local n = 0
    for _, me in M.all do
        if me.f and me.f.state == "angriff" and not me.f.free then n += 1 end
    end
    return n
end
function M.alarmed()
    for _, me in M.all do
        if me.level == "combat" or me.level == "searching" then return true end
    end
    return false
end

return M
