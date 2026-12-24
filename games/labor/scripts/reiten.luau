-- Belongs to scenes/reiten.toml. The horse and the serpent are both from skald/mount, one set of keys for the two.
local mount, combat = require("skald/mount"), require("skald/combat")
local camera = require("skald/camera")

local hero, guard = world:find("hero"), world:find("guard")
local BLOW = { clip = "hieb1", damage = 17, poise = 14, stop = 0.05, shake = 0.2, sound = "treffer_held" }
local HOOF = { soft = "vierbeiner_huf", hard = "vierbeiner_huf_stein" }

local horse = mount.new(world:find("horse"), {
    hoof = HOOF,
    trample = { damage = 24, push = 420 },
    keys = { down = "dodge" },
})
local serpent = mount.new(world:find("serpent"), {
    length = 17.6,
    wave = 0.5,
    turn = 60,
    keys = { down = "dodge" },
})
local me = combat.fighter(hero, { hp = 100, team = "hero" })
local foe = combat.fighter(guard, { hp = 90, poise = 20, team = "guard" })
ritt = { horse = horse, serpent = serpent, foe = foe, seen = {}, paces = {}, blows = 0 } -- the bot reads this

function start()
    camera.yaw, camera.pitch, camera.dist, camera.side = hero.yaw, 9, 4.6, 0.5
    world.fade = 0
    tween(1, function(k) world.fade = k end)
end

local function cry(name, e, vol)
    audio:play("vierbeiner_" .. name, { pos = e:bone("head"), vol = vol, pitch = rand(0.95, 1.05) })
end
on("ride", function(ev)
    ritt.seen[ev.what] = (ritt.seen[ev.what] or 0) + 1
    if ev.mount ~= horse then return end
    if ev.what == "refuse" or ev.what == "rear" or ev.what == "appear" then cry("wiehern", ev.who, 0.9) end
    if ev.what == "land" or ev.what == "tired" or ev.what == "here" then cry("schnauben", ev.who, 0.7) end
    if ev.what == "land" then
        local dust = { kind = "staub", count = 14, vel = UP * 0.6, spread = 1.4, size = 0.12, life = 0.9 }
        dust.pos = ev.who.pos
        fx:burst(dust)
        cam:shake(0.15)
    end
end)
on("death", function(ev)
    if ev.f == foe then guard:fall({ limp = 0 }) end
end)

-- On his own feet
local function walk(dt)
    if hero.mounted or hero.down then return end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local push = math.min(vector.magnitude(way), 1)
    if not me:ready() then return end
    hero.vel = if push > 0.1 then vector.normalize(way) * push * (if input:down("sprint") then 5.2 else 1.9) else v3()
    if push > 0.1 then turn(hero, yaw_to(v3(), way), 480, dt) end
    if input:pressed("attack") then me:attack(BLOW) end
end

-- The fins of the serpent beat with its speed. The wave through its body comes from skald/creature
local function fins()
    local e, k = serpent.e, clamp(serpent.s.speed / 17, 0.1, 1.4)
    local t = time.now * (0.8 + k)
    for name, x in { l = -1, r = 1 } do
        for i = 0, 2 do
            e:turn(`fin_{name}_{i}`, 0, -7 * math.cos(t - i * 0.8) * k, x * (4 + 11 * k * math.sin(t - i * 0.8)))
        end
    end
end

function tick(dt)
    me:update(dt)
    foe:update(dt)
    local ridden = mount.of(hero)
    if input:pressed("use") then
        local to = ridden or mount.near(hero)
        if to then to:use(hero) end
    end
    if input:pressed("lock") and not ridden then
        audio:play("vierbeiner_schnauben", { pos = hero.pos, vol = 0.3, pitch = 1.6 })
        horse:call(hero)
    end
    if ridden then
        ridden:control(input, dt)
        if input:pressed("attack") and ridden:strike(me, BLOW) then ritt.blows += 1 end
        ridden:look(camera, dt)
    else
        walk(dt)
    end
    ritt.paces[horse.e.pace] = true
    fins()
    camera.follow(if ridden == horse then horse.e else hero, nil, dt)
end

function draw()
    local ridden = mount.of(hero)
    local text = if ridden == serpent
        then "Ctrl: up    Space: down    Shift: faster    E: dismount near the ground"
        elseif ridden then "Shift: gallop    Ctrl: jump    Mouse: strike    E: dismount"
        elseif mount.near(hero) then "E: mount"
        else "Q: call the horse"
    ui:text(ui.width / 2, 1010, text, { size = 24, align = 0.5, color = { 1, 0.95, 0.88, 0.9 }, shadow = 0.8 })
    if ridden == horse then
        local wide = 220
        ui:rect(ui.width / 2 - wide / 2, 984, wide, 5, { 0, 0, 0, 0.4 })
        ui:rect(ui.width / 2 - wide / 2, 984, wide * horse.s.wind, 5, { 0.9, 0.8, 0.5, 0.9 })
    end
end
