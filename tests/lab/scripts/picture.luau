-- Belongs to scenes/picture.toml: walk out of the cave, then talk to the guard. T starts the dialogue at once.
local camera = require("skald/camera")
local story = require("skald/story")

local hero, messenger = world:find("hero"), world:find("messenger")

-- Small lights far behind both figures: at night they turn into discs of light
local LAMPS = {
    { -6.8, 13.5, 1.6 }, { -5.0, 7.0, 1.2 }, { -3.7, 10.4, 2.1 }, { -2.1, 3.6, 1.5 }, { -0.9, 8.2, 1.1 },
    { 0.8, 2.0, 2.0 }, { 2.6, 6.4, 1.4 }, { 4.8, 9.6, 1.9 }, { -9.5, 8.6, 1.3 }, { -8.2, 1.5, 1.8 },
    { -5.6, 30.2, 1.3 }, { -4.2, 31.6, 2.2 }, { 0.6, 31.4, 1.7 }, { 2.2, 29.8, 1.2 }, { 4.6, 31.0, 2.0 },
}
local lamps = {}
local function lanterns()
    for i, l in LAMPS do
        local cold = i % 4 == 0
        lamps[i] = world:spawn{
            model = if cold then "picture_lamp_cold" else "picture_lamp",
            pos = v3(l[1], world:ground(l[1], l[2]) + l[3], l[2]),
            glow = 0,
            light = {
                color = if cold then { 0.35, 0.8, 1.0 } else { 1.0, 0.5, 0.18 },
                power = 0,
                radius = 0.06,
                range = 9,
            },
        }
    end
end
-- They come on with the night
local lit = 0
local function glimmer(dt)
    lit = damp(lit, if world.mood_name == "picture_night" then 1 else 0, 6, dt)
    for i, l in lamps do
        l.visible = lit > 0.01
        l.glow = lit * (1 + 0.12 * math.sin(time.now * (5 + i % 5) + i * 2))
        l.power = 2.2 * l.glow
    end
end

function start()
    lanterns()
    camera.yaw, camera.pitch, camera.dist = 24, 4, 3.2
    hero.yaw = 24
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function talk()
    store.talk = 1
    go(function()
        hero.frozen, hero.vel = true, v3()
        hero.pos = v3(-1.9, world:ground(-1.9, 23), 23)
        hero.yaw = yaw_to(hero.pos, messenger.pos)
        messenger.yaw = yaw_to(messenger.pos, hero.pos)
        hero:look(messenger)
        messenger:look(hero)
        story.play("picture_night")
        world:mood(nil, 1.5)
        hero.frozen = false
        hero:look(nil)
        store.talk = 2
        world.fade = 1
    end)
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then 4.6 else 1.7)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    story.update(time.real_dt)
    glimmer(time.real_dt)
    if story.active then return end
    walk(dt)
    camera.follow(hero, nil, dt)
    if not store.talk and dist(hero.pos, messenger.pos) < 2.6 then talk() end
end

function draw() story.draw() end
