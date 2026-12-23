-- Belongs to scenes/start.toml. The engine calls start(), tick(dt) and draw(). All three are optional.
-- Everything a script can do: skald docs scripting
local camera = require("skald/camera")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings

local hero, crystal = world:find("hero"), world:find("crystal")
local home = crystal.pos
local lift = world:find("lift")
local low = lift.pos
local WALK, RUN = 1.9, 5.2
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it
local hint = 0 -- how visible the hint is, 0 to 1

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 10, 3.6
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function walk(dt)
    -- Input is relative to the camera: y = forward, x = right
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local right = vector.cross(ahead, UP)
    local way = ahead * input.y + right * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

-- The slab waits three seconds below, floats up to the bridge, waits, and comes back. Whoever stands on it rides along.
local function ride()
    local k = math.abs((time.now / 6) % 2 - 1) -- 1 to 0 and back in twelve seconds
    lift.pos = low + UP * 2.24 * smooth(clamp(k * 2 - 0.5, 0, 1))
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ note = CREDIT }) end
    ride()
    walk(dt)
    camera.follow(hero, nil, dt)
    -- The crystal floats and gets brighter when someone comes near
    local near = smooth((7 - dist(hero.pos, home)) / 5)
    crystal.pos = home + UP * 0.07 * math.sin(time.now * 1.4)
    crystal.yaw = time.now * 25
    crystal.glow = damp(crystal.glow, 0.6 + 2.4 * near + (store.touched or 0) * 0.4, 3, dt)
    crystal.power = 5 + 9 * crystal.glow
    hero:look(if near > 0.3 then crystal else nil)
    hint = damp(hint, if dist(hero.pos, home) < 2.4 then 1 else 0, 8, dt)
    if hint > 0.5 and input:pressed("use") then
        store.touched = math.min((store.touched or 0) + 1, 5) -- stays saved
        cam:shake(0.15)
        -- "funke" is the particle kind for sparks
        fx:burst({
            kind = "funke",
            pos = crystal.pos,
            count = 60,
            vel = UP * 1.5,
            spread = 3,
            size = 0.008,
            life = 0.9,
            gravity = 3,
            color = { 0.6, 3.0, 4.0, 1 },
        })
    end
end

function draw()
    if hint > 0.02 then
        local x, y, visible = ui:project(home + UP * 0.85)
        if visible then
            ui:text(x, y, "E  Touch", { size = 22, align = 0.5, color = { 0.85, 0.97, 1, hint }, shadow = 0.8 })
        end
    end
end
