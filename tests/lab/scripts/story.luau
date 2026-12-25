-- A camp below the pass: one conversation, one quest, one fire. The words are in dialogue/camp.talk, what is true in
-- facts.toml, the quest in quests/beacon.toml. This script only moves the hero and answers to events.
local camera = require("skald/camera")
local dialogue = require("skald/dialogue")
local story = require("skald/story")
local hud = require("skald/hud")
local journal = require("skald/journal")
local bag = require("skald/bag")
local quests = require("skald/quests")
local save = require("skald/save")
local menu = require("story/menu")

local hero, ketil = world:find("hero"), world:find("ketil")
local beacon, lantern, fire = world:find("beacon"), world:find("lantern"), world:find("campfire")
local WALK, RUN = 1.9, 4.6
local cold, busy = 0, false

function save.place() return tr("story.place", nil, "The camp below the pass") end

function start()
    audio:loop("wind", "wind", 0.35, 2)
    audio:loop("campfire", "feuer", 0.7, 1, { pos = fire.pos + UP * 0.4, range = 14 })
    if facts.beacon.lit then audio:loop("beacon", "feuer", 0.8, 1, { pos = beacon.pos + UP * 1.4, range = 18 }) end
    -- After loading everything stands where it was, there is nothing left to do here
    if world.restored then return end
    bag.give("lantern")
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 9, 3.4
    world.fade = 0
    go(function() fade_to(1, 1.4) end)
end

local function count() facts.beacon.left = 3 - bag.count("wood") end
on("item", function(e)
    -- Lighting the beacon uses the wood up, that is not wood still missing
    if e.id == "wood" and not facts.beacon.lit then count() end
end)
on("lantern_down", function()
    lantern.visible = true
    lantern.power = 3
    lantern.glow = 1
end)
on("beacon_burns", function()
    audio:loop("beacon", "feuer", 0.8, 1, { pos = beacon.pos + UP * 1.4, range = 18 })
    audio:play("heilen", { vol = 0.5, pos = beacon.pos })
end)
on("quest_step", function(e) if e.state == "done" then save.auto() end end)

-- What the hero can do here: distance, label, action
local function near()
    if busy then return nil end
    if dist(hero.pos, ketil.pos) < 1.9 then
        return tr("story.talk", nil, "Talk to Ketil"), function() dialogue.start("camp") end
    end
    for _, b in world:all("bundle") do
        if b.visible and dist(hero.pos, b.pos) < 1.5 and quests.state("beacon") == "active" then
            return tr("story.pick_up", nil, "Pick up the wood"), function()
                busy = true
                hero.vel = v3()
                hero.yaw = yaw_to(hero.pos, b.pos)
                hero:play("aufheben", { fade = 0.15 })
                wait(0.7)
                b.visible = false
                bag.give("wood")
                wait(0.6)
                busy = false
            end
        end
    end
    if dist(hero.pos, beacon.pos) < 2 and quests.state("beacon", "light") == "active" and bag.has("wood", 3) then
        return tr("story.light", nil, "Light the beacon"), function()
            busy = true
            hero.vel = v3()
            hero.yaw = yaw_to(hero.pos, beacon.pos)
            beacon.fire, world:find("far_light").fire = 9, 14
            story.play("story_beacon")
            facts.beacon.lit = true
            busy = false
        end
    end
    return nil
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 or busy then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    story.update(time.real_dt)
    if dialogue.active or story.active then
        hero.vel = v3()
        return
    end
    if input:pressed("pause") then
        menu.open()
        return
    end
    if input:pressed("lock") then
        journal.open()
        return
    end
    walk(dt)
    camera.follow(hero, nil, dt)
    local label, act = near()
    if label then
        hud.hint("use", label)
        if input:pressed("use") then go(act) end
    end
    -- Ketil looks up when someone comes near, and says something now and then
    local far = dist(hero.pos, ketil.pos)
    ketil:look(if far < 6 then hero else nil)
    cold += dt
    if cold > 26 and far > 3 and far < 11 and quests.state("beacon") == "active" then
        cold = 0
        dialogue.bark("camp/cold")
    end
end

function draw() story.draw() end
