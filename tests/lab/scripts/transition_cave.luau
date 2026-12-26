-- The cave behind the passage. use at the shore throws a stone into the water, use at the big crystal leads back,
-- this time with a cut: change_scene fades out, and the window shows the loading bar until the scene is there.
local camera = require("skald/camera")
local passage, stride = require("transition/passage"), require("transition/stride")
local hero, heart = world:find("hero"), world:find("heart")
local O = passage.OFFSET
local POND = v3(-3.5, 0, -48.6) + O
local hint, nearest, thrown = "", 1, 0

function start()
    camera.dist = 3.4
    if world.arrival then
        passage.air(1)
        return
    end
    camera.yaw, camera.pitch = 0, 8
    stride.torch()
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

local function splash(p, reach, force)
    local w = world:water(p.x, p.z)
    if not w or w.depth < 0.05 then return false end
    world:ripple(p, reach, force)
    return true
end
local function drops()
    if time.now < nearest then return end
    nearest = time.now + rand(0.4, 1.3)
    splash(POND + v3(rand(-6, 6), 0, rand(-4, 5)), 0.12, rand(0.3, 0.6))
end

local function throw(target)
    local since = hero:bone("hand_l")
    local stone = world:spawn({ model = "rock0", pos = since, scale = 0.09, rot = { rand(0, 360), 0, 0 }, snow = 0 })
    go(function()
        tween(0.8, function(k)
            stone.pos = since + (target - since) * k + UP * 5 * k * (1 - k)
            stone:rotate(900 * k, 400 * k, 0)
        end)
        stone:remove()
        if not splash(target, 0.35, 1.6) then return end
        thrown += 1
        store.transition_stones = thrown
        audio:play("sound_step_water", { pos = target, vol = 1, pitch = 0.6 })
        local spritzer = { kind = "spray", pos = target, count = 30, vel = UP * 2.2, spread = 0.9, size = 0.02 }
        spritzer.life, spritzer.gravity = 0.8, 9
        fx:burst(spritzer)
    end)
end

local function use()
    local before = hero.pos + hero.forward * 4.5
    local w = world:water(before.x, before.z)
    if dist(hero.pos, heart.pos) < 1.7 then
        hint = "E  Touch the crystal"
        if input:pressed("use") then
            stride.walks = true
            store.transition_visits = (store.transition_visits or 0) + 1
            go(function() change_scene("transition", 1) end)
        end
    elseif w and w.depth > 0.1 then
        hint = "E  Throw a stone"
        if input:pressed("use") then throw(v3(before.x, w.y, before.z)) end
    end
end

function tick(dt)
    stride.tick(dt)
    stride.abandoned()
    local z = hero.pos.z - O.z
    passage.air(passage.stage(z, -29, -19))
    drops()
    heart.glow = 1.6 + 0.5 * math.sin(time.now * 1.3)
    hint = ""
    if not stride.walks then use() end
end

function draw()
    if hint ~= "" then ui:text(ui.width / 2, 900, hint, { size = 26, align = 0.5, shadow = 0.8 }) end
end
