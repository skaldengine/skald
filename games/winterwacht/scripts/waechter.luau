-- Verhalten des Frostwächters: Abstand lesen, Angriff wählen, Pausen lassen, in Phase 2 härter werden.
local combat = require("skald/combat")
local W = { on = false }
local S = require("winterwacht/stimmung")
local boss, B, held, F
local wait_t, last, strafe, walk_t = 1.2, nil, 1, 0

local A = {
    sensen = {
        clip = "sensen",
        damage = 24,
        poise = 20,
        stop = 0.09,
        shake = 0.55,
        turn = 170,
        swing = "boss_hieb",
        range = { 0, 5.0 },
        weight = 3,
    },
    rueckhand = {
        clip = "rueckhand",
        damage = 22,
        poise = 20,
        stop = 0.09,
        shake = 0.55,
        turn = 150,
        swing = "boss_hieb",
        range = { 0, 5.0 },
        weight = 0,
    },
    spalter = {
        clip = "spalter",
        damage = 38,
        poise = 40,
        stop = 0.14,
        shake = 0.9,
        turn = 130,
        swing = "boss_hieb",
        range = { 1.5, 6.0 },
        weight = 2,
    },
    stoss = {
        clip = "stoss",
        damage = 30,
        poise = 30,
        stop = 0.11,
        shake = 0.7,
        turn = 210,
        swing = "boss_hieb",
        range = { 3.8, 9.5 },
        weight = 3,
    },
    eiswelle = { clip = "eiswelle", turn = 0, range = { 0, 14 }, weight = 0.8 },
}

function W.start(b, bf, h, hf)
    boss, B, held, F = b, bf, h, hf
    W.on, W.wild, wait_t = true, false, 1.4
    boss:base("stand")
    boss:look(held)
end

function W.stop()
    W.on = false
    if boss then
        boss.vel = v3()
        boss:attack_end()
    end
end

function W.can_rage() return B and B:ready() end

function W.schrei(b)
    for i = 1, 10 do
        go(function()
            wait(i * 0.14)
            local d = b.forward
            fx:burst({
                kind = "staub",
                pos = b:bone("head") + d * 0.4,
                count = 9,
                vel = d * 5,
                spread = 1.1,
                size = 0.10,
                grow = 6,
                life = 1.1,
                drag = 2.5,
                color = { 0.75, 0.88, 1, 0.22 },
            })
        end)
    end
end

function W.wut()
    B:action("wut", "wut", { fade = 0.25, invuln = { 0, 4 } })
    W.wild, last = true, "wut"
end

function W.taumeln()
    if B.state == "wut" then return end
    B:action("taumeln", "taumeln", { fade = 0.10 })
    audio:play("boss_schmerz", { pos = boss.pos, vol = 1, pitch = 0.85 })
    cam:shake(0.5)
    wait_t = 0.5
end

-- Eisspitzen: brechen aus dem Boden, treffen einmal, zerfallen
local function spitze(p, scale)
    local y = world:ground(p.x, p.z)
    local e = world:spawn({
        model = if rand() < 0.5 then "eis0" else "eis1",
        pos = v3(p.x, y - 2.2 * scale, p.z),
        rot = { rand(0, 360), rand(-14, 14), rand(-14, 14) },
        scale = scale,
        snow = 0.2,
    })
    S.schnee_stoss(v3(p.x, y, p.z), 10, 0.7)
    go(function()
        local hit = false
        tween(0.16, function(q)
            e.pos = v3(p.x, y - 2.2 * scale * (1 - q), p.z)
            if not hit and q > 0.3 and W.on and dist(held.pos, p) < 0.95 * scale + 0.35 then
                hit = true
                combat.damage(
                    F,
                    B,
                    { damage = 26, poise = 30, stop = 0.08, shake = 0.6, knock = 1.2 },
                    held.pos + UP,
                    UP
                )
            end
        end)
        wait(rand(1.6, 2.4))
        fx:burst({
            kind = "brocken",
            pos = e.pos + UP * scale,
            count = 18,
            area = v3(0.2, 0.5, 0.2) * scale,
            vel = UP,
            spread = 1.8,
            size = 0.03,
            life = 1.2,
            gravity = 9.8,
            color = { 0.5, 0.78, 1, 1 },
        })
        tween(0.35, function(q) e.dissolve = q end)
        e:remove()
    end)
end

local function welle()
    audio:play("stampfer", { pos = boss.pos, vol = 1 })
    audio:play("eiswelle", { pos = boss.pos, vol = 1 })
    cam:shake(0.9)
    local c, yaw = boss.pos, yaw_to(boss.pos, held.pos)
    local arc = if W.wild then 180 else 62
    go(function()
        for ring = 1, (if W.wild then 6 else 5) do
            local r = 1.2 + ring * 1.55
            local n = math.floor(math.rad(arc * 2) * r / 1.35)
            for i = 0, n do
                local a = yaw - arc + 2 * arc * (i + (ring % 2) * 0.5) / math.max(n, 1)
                local p = c + dir_of(a) * (r + rand(-0.15, 0.15))
                if vector.magnitude(flat(p)) < 13 then spitze(p, rand(0.42, 0.62) + ring * 0.03) end
            end
            wait(if W.wild then 0.20 else 0.17)
        end
    end)
end

on("clip:welle", function(ev)
    if ev.f == B then welle() end
end)

on("clip:kette", function(ev)
    -- Nach dem Sensenhieb folgt oft die Rückhand
    if ev.f == B and W.on and dist(boss.pos, held.pos) < 5.5 and rand() < (if W.wild then 0.8 else 0.5) then
        local a = table.clone(A.rueckhand)
        a.speed, a.fade = if W.wild then 1.15 else 1, 0.18
        B:attack(a)
    end
end)

function W.aufschlag()
    local _, tip = boss:blade()
    local p = v3(tip.x, world:ground(tip.x, tip.z), tip.z)
    audio:play("stampfer", { pos = p, vol = 1 })
    cam:shake(0.8 * clamp(1.4 - dist(p, held.pos) / 12, 0.2, 1))
    S.schnee_stoss(p, 80, 1.2)
    fx:stamp({ pos = p, dir = boss.forward, len = 2.2, width = 0.5, depth = 0.12, pack = 1 })
    if not W.wild then return end
    local d = boss.forward
    go(function()
        for i = 1, 4 do
            wait(0.09)
            local q = p + d * (i * 1.15)
            if vector.magnitude(flat(q)) < 12.8 then spitze(q, 0.62) end
        end
    end)
end

local function waehlen(d)
    local sum, list = 0, {}
    for name, a in A do
        if a.weight > 0 and d >= a.range[1] and d <= a.range[2] and name ~= last then
            table.insert(list, { name, a.weight * (if name == "eiswelle" and W.wild then 2.4 else 1) })
        end
    end
    -- Tabellen haben keine feste Reihenfolge, Wiederholungen brauchen aber eine
    table.sort(list, function(x, y) return x[1] < y[1] end)
    for _, k in list do
        sum += k[2]
    end
    local r = rand(0, sum)
    for _, k in list do
        r -= k[2]
        if r <= 0 then return k[1] end
    end
    return nil
end

function W.update(dt)
    if not W.on or B:dead() then return end
    if not B:ready() then
        boss.vel = v3()
        return
    end
    local d = dist(boss.pos, held.pos)
    local to = yaw_to(boss.pos, held.pos)
    turn(boss, to, if W.wild then 130 else 95, dt)
    wait_t -= dt
    walk_t -= dt
    if walk_t <= 0 then
        walk_t = rand(1.4, 2.6)
        strafe = if rand() < 0.5 then -1 else 1
    end
    if wait_t <= 0 and math.abs(wrap(to - boss.yaw)) < 40 then
        local name = waehlen(d)
        if name then
            last = name
            local a = table.clone(A[name])
            a.speed = (if W.wild then 1.18 else 1) * rand(0.96, 1.04)
            wait_t = if W.wild then rand(0.25, 0.8) else rand(0.7, 1.6)
            if a.damage then
                B:attack(a)
            else
                B:action("zauber", a.clip, { fade = 0.2, speed = a.speed, turn = 60 })
            end
            if rand() < 0.6 then audio:play("boss_laut", { pos = boss.pos, vol = 0.8, pitch = rand(0.9, 1.05) }) end
            return
        end
    end
    -- Gehen: heran, oder lauernd seitwärts
    local f = dir_of(to)
    local side = v3(-f.z, 0, f.x) * strafe
    if d > 4.4 then
        boss.vel = f * (if d > 8 then 3.0 else 2.1) + side * 0.3
    elseif d < 2.4 then
        boss.vel = f * -0.9
    else
        boss.vel = side * 0.8 + f * 0.2
    end
end

return W
