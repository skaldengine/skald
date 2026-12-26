local ai = require("skald/ai")
local M = { all = {} }

local BLUE = { ai_w_cloak = "ai_blue", ai_w_scarf = "ai_blue", ai_w_fur = "ai_fur", ai_w_tunic = "ai_brown" }
local GREEN = { ai_w_cloak = "ai_green", ai_w_scarf = "ai_green", ai_w_fur = "ai_fur" }
local BROWN = { ai_w_cloak = "ai_brown", ai_w_scarf = "ai_w_tunic" }

local SPEER = {
    { clip = "push1", damage = 15, poise = 12, reach = { 1.2, 2.7 }, turn = 300, stop = 0.05, shake = 0.3 },
    { clip = "push2", damage = 21, poise = 18, reach = { 1.0, 2.4 }, turn = 260, stop = 0.07, shake = 0.4 },
}
local SWORD = {
    { clip = "swing1", damage = 13, poise = 10, reach = { 0.8, 1.9 }, turn = 300, stop = 0.05, shake = 0.25 },
    { clip = "swing2", damage = 14, poise = 10, reach = { 0.8, 1.9 }, turn = 300, stop = 0.05, shake = 0.25 },
    { clip = "heavy", damage = 26, poise = 24, reach = { 1.2, 2.4 }, turn = 240, stop = 0.09, shake = 0.5 },
}
for _, h in SWORD do
    h.speed = 0.8
end
local ARC = {
    clip = "shot",
    at = 1.36,
    damage = 14,
    poise = 14,
    speed = 36,
    range = { 7, 36 },
    every = { 1.8, 3.6 },
    sound = "hits_hero",
}

local function figure(name, art, p, yaw, colour)
    local e = world:spawn({ name = name, character = art, pos = p, rot = { yaw, 0, 0 }, paint = colour })
    e:play(if art == "ai_arc" then "arc" elseif art == "ai_speer" then "sentry" else "stand", { start = rand(0, 1) })
    e:stop(0.2)
    return e
end
local function extra(e, shape, wo, off, rot)
    local h = world:spawn({ model = shape, pos = e.pos })
    h:attach(e, wo, off, rot)
    return h
end

local function sentry(name, art, p, yaw, o)
    local e = figure(name, art, p, yaw, BLUE)
    extra(e, "ai_helm", "head", v3(0, 0, 0))
    o.team, o.hp, o.poise, o.squad = "fort", o.hp or 60, 26, o.squad or "sentry"
    o.attacks = if art == "ai_speer" then SPEER else SWORD
    o.speed = 4.3
    local me = ai.guard(e, o)
    me.stance = if art == "ai_speer" then "speer" else "fight"
    me.rest_pose = if art == "ai_speer" then "sentry" else "stand"
    table.insert(M.all, me)
    return me
end
local function bowman(name, p, yaw, o)
    local e = figure(name, "ai_arc", p, yaw, GREEN)
    extra(e, "ai_arc", "hand_left", v3(0, 0, 0))
    extra(e, "ai_quiver", "chest", v3(0.12, 0.05, 0.20), v3(0, 0, -22))
    o.team, o.hp, o.poise, o.squad = "fort", 40, 18, "sentry"
    o.arrow, o.bow, o.post, o.yaw, o.stay = "ai_arrow", ARC, p, yaw, true
    local me = ai.archer(e, o)
    table.insert(M.all, me)
    return me
end

function M.start()
    sentry("ulf", "ai_sword", v3(-13, 0, 8.5), 90, {
        route = { v3(-13, 0, 8.5), v3(-3.5, 0, 8.2), v3(1.2, 0, 4.4),
            v3(-0.6, 0, -4.6), v3(-7, 0, -6), v3(-13.6, 0, -3) },
    })
    sentry("grim", "ai_speer", v3(6, 0, -8), -90, {
        route = { v3(6, 0, -8), v3(-3, 0, -10.5), v3(5, 0, -13.4), v3(14.2, 0, -12.6), v3(14, 0, -9.4) },
        wait = 5,
    })
    sentry("sven", "ai_sword", v3(-17.8, 3.6, 8), 180, {
        route = {
            v3(-17.8, 3.6, 8),
            v3(-17.4, 3.6, 13.6),
            v3(-8, 3.6, 13.8),
            v3(8, 3.6, 13.8),
            v3(17.4, 3.6, 13.4),
            v3(17.8, 3.6, 2),
        },
    })
    sentry("arn", "ai_speer", v3(-6, 3.6, -15.8), 90, {
        route = { v3(-16.8, 3.6, -14.8), v3(6, 3.6, -15.8), v3(17.4, 3.6, -15.4), v3(4, 0, -11.5) },
    })
    sentry("odd", "ai_speer", v3(0, 0, 33), 0, {
        route = { v3(0, 0, 33), v3(3.2, 0, 43), v3(-4, 0, 38), v3(0.4, 0, 31), v3(0, 0, 8) },
        wait = 2,
    })
    sentry("bern", "ai_speer", v3(2.7, 0, 9.4), 200, { post = v3(2.7, 0, 9.4), yaw = 200 })
    bowman("aki", v3(0.6, 3.6, 15.3), 180, {})
    bowman("eirik", v3(17.3, 3.6, 15), 215, {})
    bowman("leif", v3(17.2, 3.6, -17), 300, {})
    for i, n in { "tilda", "jorn", "maris" } do
        local e = figure(n, "ai_people", v3(-8 + i * 2.2, 0, 6), i * 100, BROWN)
        local me = ai.civilian(e, {
            team = "fort",
            plan = { { 0, if i == 1 then "work" elseif i == 2 then "sit" else "talk" }, { 23, "sit" } },
            safe = "hide",
            squad = "people",
        })
        table.insert(M.all, me)
    end
    ai.spots.hour = 22
end

on("ai:level", function(ev)
    local me = ev.me
    if me.stance then me.e:base(if ev.level == "combat" then me.stance else me.rest_pose) end
end)

function M.attackers()
    local n = 0
    for _, me in M.all do
        if me.f and me.f.state == "attack" and not me.f.free then n += 1 end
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
