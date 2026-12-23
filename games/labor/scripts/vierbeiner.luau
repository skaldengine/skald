-- Gehört zu scenes/vierbeiner.toml. Die Szene führt sich selbst vor: Ein Reiter dreht seine Runde durch das Tal, ein
-- Rudel Wölfe wittert ihn, hetzt ihn und stellt ihn, das Pferd wehrt sich. Sobald jemand steuert, gehört das Pferd ihm.
-- WASD, Umschalt = Galopp, E = auf- und absteigen, Angriff = ausschlagen oder steigen
local camera, combat = require("skald/camera"), require("skald/combat")
local beast, pack = require("skald/beast"), require("skald/pack")

local horse, rider, wild = world:find("pferd"), world:find("reiter"), world:find("wildpferd")
local WEG = {
    { 0, 30 }, { 22, 33 }, { 43, 20 }, { 50, -4 }, { 38, -28 }, { 12, -38 },
    { -14, -34 }, { -38, -24 }, { -47, 2 }, { -36, 24 }, { -18, 27 },
}
-- Rundweg in kurzen Stücken: weicher Bogen durch die Punkte, derselbe liegt als Pfad im Gelände
local ROUTE = {}
for i = 1, #WEG do
    local a, b, c, d = WEG[(i - 2) % #WEG + 1], WEG[i], WEG[i % #WEG + 1], WEG[(i + 1) % #WEG + 1]
    for k = 0, 7 do
        local t = k / 8
        local f = function(j)
            return b[j]
                + 0.5 * t * (c[j] - a[j] + t * (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]
                    + t * (3 * (b[j] - c[j]) + d[j] - a[j])))
        end
        table.insert(ROUTE, v3(f(1), 0, f(2)))
    end
end

-- Ablauf der Vorführung: ab Sekunde, Geschwindigkeit des Pferds
local PLAN = { { 0, 1.6 }, { 5, 3.7 }, { 11, 6.2 }, { 16, 11.5 }, { 40, 0 } }
local BITE = "vierbeiner_biss"
local KICK = { clip = "kick", damage = 34, bone = "hoofh_l", radius = 0.3, knock = 3, shake = 0.5 }
local REAR = { clip = "rear", damage = 40, bone = "hoof_l", radius = 0.35, knock = 3, shake = 0.6 }

local h = { e = horse, next = 2, show = true, since = 0 }
local wolves = {}
h.f = combat.fighter(horse, { hp = 400, poise = 1000, team = "mensch" })
for i = 1, 5 do
    local e = world:find("wolf" .. i)
    table.insert(wolves, combat.fighter(e, { hp = 70, poise = 12, team = "rudel" }))
end
local rudel = pack.new(wolves, {
    home = v3(26, 0, 8),
    roam = 9,
    ring = 5.6,
    sight = 30,
    run = 11.6,
    bite = { clip = "bite", damage = 6, bone = "jaw", radius = 0.2, turn = 220, swing = BITE },
    lunge = { clip = "lunge", damage = 11, bone = "jaw", radius = 0.24, turn = 120, swing = BITE },
})
vier = { h = h, wolves = wolves, paces = {}, attacks = 0, howls = 0 } -- der Bot liest mit

function start()
    camera.yaw, camera.pitch, camera.dist, camera.height, camera.side = horse.yaw + 24, 7, 6.4, 1.35, 0.8
    camera.fov = 48
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
    rider:mount(horse, 0)
    wild:play("graze", { fade = 0 })
end

local function cry(name, e, vol, o)
    o = o or {}
    local pitch = (o.pitch or 1) * rand(0.94, 1.06)
    audio:play("vierbeiner_" .. name, { pos = e:bone("head"), vol = vol, pitch = pitch, range = o.range })
end
on("pack_howl", function(ev)
    vier.howls += 1
    cry("heulen", ev.who, 1, { range = 160 })
end)
on("pack_growl", function(ev) cry("knurren", ev.who, 0.7) end)
on("step", function(ev)
    if ev.who ~= horse and ev.who ~= wild then return end
    local ground = if ev.on then "huf_stein" else "huf"
    audio:play("vierbeiner_" .. ground, { pos = ev.pos, vol = 0.25 + 0.5 * ev.force, pitch = rand(0.9, 1.1) })
    if ev.force > 0.8 and not ev.on then
        fx:burst({ kind = "staub", pos = ev.pos, count = 5, vel = UP * 0.5, spread = 0.7, size = 0.09, life = 0.8 })
    end
end)
on("anim", function(ev)
    if ev.name == "an" and combat.of(ev.who) and combat.of(ev.who).team == "rudel" then vier.attacks += 1 end
end)
on("damage", function(ev)
    if ev.f == h.f then
        horse:play("hurt", { fade = 0.05 })
        cry("schnauben", horse, 0.8)
    else
        cry("jaulen", ev.f.e, 0.9)
    end
    fx:burst({ kind = "staub", pos = ev.pos, count = 14, vel = ev.dir * 1.2, spread = 1.2, size = 0.05, life = 0.7 })
end)

-- Womit wehrt sich das Pferd? Vorn mit den Vorderhufen, hinten mit den Hinterhufen
local function defend(reach)
    if not h.f:ready() or h.speed > 1.5 then return end
    for _, f in wolves do
        local d = flat(f.e.pos - horse.pos)
        local ahead = vector.dot(d, dir_of(horse.yaw))
        local aside = math.abs(vector.dot(d, vector.cross(dir_of(horse.yaw), UP)))
        if not f:dead() and aside < 1.3 and math.abs(ahead) < reach then
            h.f:attack(if ahead > 0 then REAR else KICK)
            if ahead > 0 then cry("wiehern", horse, 0.9) end
            return
        end
    end
end

local function tour(dt)
    h.since += dt
    local speed = 0
    for _, p in PLAN do
        if h.since >= p[1] then speed = p[2] end
    end
    if h.since > 6 and not h.sung then
        h.sung = true
        rudel:sing()
    end
    if h.since > 14 and not rudel.prey and rudel.mood ~= "flee" then rudel:hunt(horse) end
    if speed == 0 then
        beast.halt(h, dt)
        h.guard = (h.guard or 2.5) - dt
        if h.guard < 0 then
            h.guard = 1.2
            defend(3.4)
        end
        -- Das Rudel ist fort: weiter im Schritt
        if rudel.mood == "flee" and h.since > 60 then h.since = 0 end
        return
    end
    if beast.steer(h, ROUTE[h.next], speed, { turn = 90, stop = 0 }, dt) < 2 + speed * 0.35 then
        h.next = h.next % #ROUTE + 1
    end
end

local function play(dt)
    if rider.mounted then
        if input:pressed("use") and (h.speed or 0) < 1 and rider.seated >= 1 then rider:dismount() end
        if input:pressed("attack") then defend(5) end
        beast.ride(h, input.x, input.y, input:down("sprint"), { walk = 1.6, trot = 3.7, gallop = 11.5, turn = 110 }, dt)
        return
    end
    beast.halt(h, dt)
    if dist(rider.pos, horse.pos) < 2.6 and input:pressed("use") then
        rider.vel = v3()
        rider:mount(horse)
        return
    end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local push = math.min(vector.magnitude(way), 1)
    rider.vel = if push > 0.1 then vector.normalize(way) * push * (if input:down("sprint") then 5.2 else 1.9) else v3()
    if push > 0.1 then turn(rider, yaw_to(v3(), way), 480, dt) end
end

function tick(dt)
    if h.show and (math.abs(input.x) + math.abs(input.y) > 0.2 or input:pressed("use")) then
        h.show = false
        h.hint = 6
    end
    h.f:update(dt)
    if not h.f:ready() then
        h.speed = 0
    elseif h.show then
        tour(dt)
    else
        if not rudel.prey and rudel.mood == "roam" and dist(horse.pos, rudel.all[1].e.pos) < rudel.sight then
            rudel:hunt(horse)
        end
        play(dt)
    end
    vier.paces[horse.pace] = true
    pack.update(dt)
    if h.show and not vier.fest then camera.yaw = damp(camera.yaw, horse.yaw + 24, 0.6, dt) end
    camera.follow(if rider.mounted then horse else rider, nil, dt)
end

function draw()
    local left = (h.hint or 0) - time.dt
    h.hint = left
    if left > 0 then
        local o = { size = 24, align = 0.5, color = { 1, 0.95, 0.88, math.min(left, 1) }, shadow = 0.8 }
        ui:text(ui.width / 2, 950, "Move: ride    Sprint: gallop    E: dismount and mount    Attack: kick or rear", o)
    end
end
