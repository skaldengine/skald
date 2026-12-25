-- Der Wächter: Abstand halten, zuschlagen, Pausen lassen. In der zweiten Hälfte zwei Klingen und das Gewitter
local combat = require("skald/combat")
local S = require("kampf/stand")
local G = require("kampf/gewitter")
local W = {}
local e = S.waechter
local pause, seite, wechsel, letzter = 1.6, 1, 0, ""

local ANGRIFFE = {
    { clip = "hieb1", damage = 15, poise = 14, turn = 200, pitch = 0.85, weit = 2.7, folgt = true },
    { clip = "schwer", damage = 26, poise = 26, turn = 170, pitch = 0.75, weit = 3.2, stop = 0.1 },
    { clip = "kreuz", damage = 30, poise = 26, turn = 220, pitch = 0.8, weit = 3.1, stop = 0.1, ab = 2 },
}
local FOLGE = { clip = "hieb2", damage = 15, poise = 12, turn = 160, pitch = 0.9, sound = "treffer_held" }
for _, a in ANGRIFFE do
    a.sound = "treffer_held"
end

function W.start()
    W.f = combat.fighter(e, { hp = 420, poise = 60, poise_regen = 6, team = "kreis" })
    e:look(S.held)
end

local function waehlen(d)
    local list = {}
    for _, a in ANGRIFFE do
        if d < a.weit and S.phase >= (a.ab or 1) and a.clip ~= letzter then table.insert(list, a) end
    end
    return list[math.floor(rand(0, #list)) + 1]
end

-- Halbes Leben: der Sturm schlägt in die zweite Klinge, sie fliegt in die linke Hand
on("phase", function(ev)
    S.phase = ev.n
    S.zaehl("phase")
    W.f:action("ruf", "ruf", { fade = 0.2, invuln = { 0, 2.0 } })
    G.aufziehen(3)
    local k = S.zweites
    go(function()
        wait(0.6)
        G.blitz(k.pos - UP * 0.6)
        k.glow = 1
        local p = k.pos
        tween(0.55, function(q)
            k.pos = p + (e:bone("hand_l") - p) * q + UP * 1.4 * math.sin(math.pi * q)
            k:rotate(70 + 540 * q, 0, -80 * (1 - q))
        end)
        k:attach(e, "hand_links", v3(0.10, 0, 0))
        S.zweihaendig = true
        audio:play("klirren", { pos = k.pos, vol = 0.9 })
        e:base("zwei")
    end)
end)

on("clip:ruf", function(ev)
    if ev.f ~= W.f or S.phase < 2 then return end
    -- Einer auf den Herausforderer, zwei daneben
    local p = S.held.pos
    G.ruf(p, W.f, combat.of(S.held))
    for i = 1, 2 do
        local d = dir_of(rand(0, 360)) * rand(2.6, 4.5)
        go(function()
            wait(i * 0.25)
            if S.ort == "kampf" then G.ruf(p + d, W.f, combat.of(S.held)) end
        end)
    end
end)
on("clip:frei", function(ev)
    local a = W.f and ev.f == W.f and W.f.act
    if a and a.folgt and dist(e.pos, S.held.pos) < 2.9 and rand() < 0.6 then W.f:attack(FOLGE) end
end)

function W.tick(dt)
    local f = W.f
    f:update(dt, S.held)
    if f:dead() or S.ort ~= "kampf" then
        e.vel = v3()
        return
    end
    if not f:ready() or f.state ~= "frei" then return end
    if S.phase == 1 and f.hp < f.max_hp / 2 then
        emit("phase", { n = 2 })
        return
    end
    local d, hin = dist(e.pos, S.held.pos), yaw_to(e.pos, S.held.pos)
    turn(e, hin, 150, dt)
    pause -= dt
    wechsel -= dt
    if wechsel <= 0 then
        wechsel, seite = rand(1.2, 2.4), if rand() < 0.5 then -1 else 1
    end
    if pause <= 0 and math.abs(wrap(hin - e.yaw)) < 35 then
        if S.phase == 2 and letzter ~= "ruf" and rand() < 0.35 then
            letzter, pause = "ruf", rand(0.6, 1.2)
            f:action("ruf", "ruf", { fade = 0.2 })
            return
        end
        local a = waehlen(d)
        if a then
            letzter, pause = a.clip, rand(0.7, 1.5) / S.phase
            f:attack(a)
            return
        end
    end
    local vor = dir_of(hin)
    local quer = v3(-vor.z, 0, vor.x) * seite
    e.vel = if d > 2.6 then vor * 2.2 + quer * 0.4 elseif d < 1.6 then vor * -0.8 else quer * 0.8 + vor * 0.2
end

return W
