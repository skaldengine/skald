-- Belongs to scenes/einsturz.toml: a house and a footbridge that come down when they lose what carries them.
-- The engine knows the load of both, see breakables/einsturz.toml. This script only strikes, and says what fell.
local camera = require("skald/camera")

local hero, ogre = world:find("hero"), world:find("ogre")
local house, bridge = world:find("house"), world:find("footbridge")
local RUN, WALK = 5.2, 1.9
local CHARGE = 7.5
local goal -- where the ogre runs to
local told, since = "", -99
fallen = {} -- names of what came down, for the bot

-- A pier of the front goes: the wall stands on three of them
function knock_out(x)
    local at = house.pos + v3(x, 0.7, 1.8)
    world:blast({ pos = at + v3(0, 0, 0.7), radius = 2.2, power = 5200, lift = 0.1 })
    audio:play("physik_knall", { pos = at, range = 160 })
    cam:shake(0.6)
end

-- The ogre runs along the footbridge, through its legs. `[smash]` in its file does the rest
function charge()
    if goal then return end
    local far = if ogre.pos.x > 0 then -8.6 else 8.6
    goal = v3(far, 0, ogre.pos.z)
end

local function run_ogre(dt)
    if not goal then
        ogre.vel = v3()
        return
    end
    local way = flat(goal - ogre.pos)
    if vector.magnitude(way) < 0.6 then
        goal = nil
        return
    end
    turn(ogre, yaw_to(v3(), way), 300, dt)
    ogre.vel = vector.normalize(way) * CHARGE
end

local function throw()
    local dir = vector.normalize(cam.target - cam.pos)
    local b = world:spawn({
        model = "physik_kugel",
        pos = hero.pos + UP * 1.55 + dir * 0.7,
        mass = 70,
        collider = { shape = "sphere", size = { 0.2 }, material = "stone", fast = true },
    })
    b.speed = dir * 21 + UP * 2
    go(function()
        wait(20)
        b:remove()
    end)
end

on("collapse", function(e)
    table.insert(fallen, e.who.name)
    told = string.format("%s: %.1f t came down, %d %% still stand", e.who.name, e.mass / 1000, e.left * 100)
    since = time.now
    cam:shake(0.7 * smooth((30 - dist(e.pos, cam.pos)) / 24))
end)

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 9, 4.2
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

local pier = 0
function tick(dt)
    walk(dt)
    run_ogre(dt)
    if input:pressed("attack") then throw() end
    if input:pressed("heavy") then
        pier += 1
        knock_out(({ -2, 0, 2 })[(pier - 1) % 3 + 1])
    end
    if input:pressed("use") then charge() end
    camera.follow(hero, nil, dt)
end

function draw()
    local look = { size = 22, align = 0.5, color = { 0.98, 0.92, 0.8, 0.9 }, shadow = 0.8 }
    local keys = "<key:attack> throw    <key:heavy> blow up a pier    <key:use> the ogre runs"
    ui:label(ui.width * 0.5, 1010, keys, { style = "button", align = 0.5, shadow = 1 })
    if time.now - since < 6 then ui:text(ui.width * 0.5, 110, told, look) end
end
