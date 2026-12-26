local combat = require("skald/combat")
local S = require("fight/stand")
local G = require("fight/thunderstorm")
local W = {}
local e = S.watchman
local pause, side, change, last = 1.6, 1, 0, ""

local ATTACKS = {
    { clip = "swing1", damage = 15, poise = 14, turn = 200, pitch = 0.85, far = 2.7, follows = true },
    { clip = "heavy", damage = 26, poise = 26, turn = 170, pitch = 0.75, far = 3.2, stop = 0.1 },
    { clip = "cross", damage = 30, poise = 26, turn = 220, pitch = 0.8, far = 3.1, stop = 0.1, ab = 2 },
}
local SEQUENCE = { clip = "swing2", damage = 15, poise = 12, turn = 160, pitch = 0.9, sound = "hits_hero" }
for _, a in ATTACKS do
    a.sound = "hits_hero"
end

function W.start()
    W.f = combat.fighter(e, { hp = 420, poise = 60, poise_regen = 6, team = "circle" })
    e:look(S.hero)
end

local function choose(d)
    local list = {}
    for _, a in ATTACKS do
        if d < a.far and S.phase >= (a.ab or 1) and a.clip ~= last then table.insert(list, a) end
    end
    return list[math.floor(rand(0, #list)) + 1]
end

on("phase", function(ev)
    S.phase = ev.n
    S.count("phase")
    W.f:action("call", "call", { fade = 0.2, invuln = { 0, 2.0 } })
    G.gather(3)
    local k = S.second
    go(function()
        wait(0.6)
        G.lightning(k.pos - UP * 0.6)
        k.glow = 1
        local p = k.pos
        tween(0.55, function(q)
            k.pos = p + (e:bone("hand_l") - p) * q + UP * 1.4 * math.sin(math.pi * q)
            k:rotate(70 + 540 * q, 0, -80 * (1 - q))
        end)
        k:attach(e, "hand_left", v3(0.10, 0, 0))
        S.twohanded = true
        audio:play("clatter", { pos = k.pos, vol = 0.9 })
        e:base("two")
    end)
end)

on("clip:call", function(ev)
    if ev.f ~= W.f or S.phase < 2 then return end
    local p = S.hero.pos
    G.call(p, W.f, combat.of(S.hero))
    for i = 1, 2 do
        local d = dir_of(rand(0, 360)) * rand(2.6, 4.5)
        go(function()
            wait(i * 0.25)
            if S.place == "fight" then G.call(p + d, W.f, combat.of(S.hero)) end
        end)
    end
end)
on("clip:free", function(ev)
    local a = W.f and ev.f == W.f and W.f.act
    if a and a.follows and dist(e.pos, S.hero.pos) < 2.9 and rand() < 0.6 then W.f:attack(SEQUENCE) end
end)

function W.tick(dt)
    local f = W.f
    f:update(dt, S.hero)
    if f:dead() or S.place ~= "fight" then
        e.vel = v3()
        return
    end
    if not f:ready() or f.state ~= "free" then return end
    if S.phase == 1 and f.hp < f.max_hp / 2 then
        emit("phase", { n = 2 })
        return
    end
    local d, toward = dist(e.pos, S.hero.pos), yaw_to(e.pos, S.hero.pos)
    turn(e, toward, 150, dt)
    pause -= dt
    change -= dt
    if change <= 0 then
        change, side = rand(1.2, 2.4), if rand() < 0.5 then -1 else 1
    end
    if pause <= 0 and math.abs(wrap(toward - e.yaw)) < 35 then
        if S.phase == 2 and last ~= "call" and rand() < 0.35 then
            last, pause = "call", rand(0.6, 1.2)
            f:action("call", "call", { fade = 0.2 })
            return
        end
        local a = choose(d)
        if a then
            last, pause = a.clip, rand(0.7, 1.5) / S.phase
            f:attack(a)
            return
        end
    end
    local before = dir_of(toward)
    local across = v3(-before.z, 0, before.x) * side
    e.vel = if d > 2.6
        then before * 2.2 + across * 0.4
        elseif d < 1.6 then before * -0.8
        else across * 0.8 + before * 0.2
end

return W
