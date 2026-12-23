-- Belongs to scenes/effekte.toml. Plays the effects of the library one after the other, on the bank and on the water.
local camera = require("skald/camera")
local hero, mill = world:find("hero"), world:find("mill")
local WALK, RUN = 1.9, 5.2
local BANK, WATER = v3(2.6, 0, 7.6), v3(2.4, -0.6, 3.4)

-- Name, place, seconds until the next one, more options
local SHOW = {
    { "stone_hit", BANK + UP * 0.9, 1.6 },
    { "metal_hit", BANK + UP * 1.1, 1.6 },
    { "wood_hit", BANK + UP * 0.9, 1.6 },
    { "dust_puff", BANK, 1.8 },
    { "splash", WATER, 2.0 },
    { "magic", BANK + UP * 0.6, 2.6 },
    { "explosion", BANK + UP * 0.3, 4.5 },
    { "collapse", BANK, 3.4 },
}
store.shown = 0

function start()
    camera.yaw, camera.pitch, camera.dist = -24, 8, 4.4
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
    go(function()
        wait(1.5)
        while true do
            for _, s in SHOW do
                local p = s[2]
                if p.y >= -0.3 then p = v3(p.x, world:ground(p.x, p.z) + p.y, p.z) end
                store.last = s[1]
                local id = fx:play(s[1], { pos = p })
                store.shown += 1
                wait(s[3])
                fx:stop(id) -- some of them would go on for ever
            end
        end
    end)
    -- A beam of the mill gives way now and then: embers, and what falls burns on in the grass
    go(function()
        while true do
            wait(rand(3, 6))
            local id = fx:play("embers", { pos = mill.pos + v3(rand(-1, 2), 6, 1.5), scale = 0.5, rate = 6 })
            wait(0.8)
            fx:stop(id)
        end
    end)
end

function tick(dt)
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
