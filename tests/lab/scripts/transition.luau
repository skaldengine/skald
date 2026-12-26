-- The meadow in the evening. Who runs into the passage arrives in the cave and does not notice:
-- world:prepare builds it meanwhile, world:load(…, { shift, carry, data }) changes over in the middle bend.
local camera = require("skald/camera")
local passage, stride = require("transition/passage"), require("transition/stride")
local hero = world:find("hero")
local way = false

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 8, 3.4
    stride.torch()
    audio:loop("wind", "wind", 0.3, 1)
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

function tick(dt)
    stride.tick(dt)
    stride.abandoned()
    local z = hero.pos.z
    passage.air(1 - passage.stage(z, -14, -3))
    audio:loop("wind", "wind", 0.3 * passage.stage(z, -16, 0), 0.5)
    if z < 6 then world:prepare("transition_cave") end
    if z < passage.SEAM and not way then
        way = true
        world:load("transition_cave", {
            shift = passage.OFFSET,
            carry = { "hero" },
            data = { from = "meadow", walked = time.now },
        })
    end
end

function draw()
    if (store.transition_visits or 0) > 0 and time.now < 5 then
        local a = math.min(5 - time.now, 1)
        local text = "The hill let you go again."
        ui:text(ui.width / 2, 900, text, { size = 26, align = 0.5, shadow = 0.8, color = { 1, 1, 1, a } })
    end
end
