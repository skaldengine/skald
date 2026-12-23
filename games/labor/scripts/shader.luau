-- Belongs to scenes/shader.toml. Shaders only draw: here is what changes their values.
-- shade() for one thing, compute() for a step with memory, screen() for the whole picture. E switches the ink on.
local camera = require("skald/camera")
local hero, ice, pool = world:find("hero"), world:find("ice"), world:find("pool")
local light, ash = world:find("light"), world:find("ash")
local WALK, RUN = 1.9, 5.2
local HALF = 0.82 * pool.scale -- from the middle of the pool to its rim, the same number as in pool.slang

--- Something falls into the pool, x and z from -1 to 1 across it
local function drop(x: number, z: number, deep: number)
    world:compute("ripples", { at = { x * 0.5 + 0.5, z * 0.5 + 0.5 }, drop = deep })
    wait(0.05) -- long enough for a step of the grid, whatever the frame rate is
    world:compute("ripples", { drop = 0 })
end
local function rain()
    while true do
        drop(rand(-0.8, 0.8), rand(-0.8, 0.8), rand(0.03, 0.09))
        wait(rand(0.3, 0.9))
    end
end
--- Every few seconds something bigger, with a ring of light that runs over the rim
local function pulse()
    while true do
        wait(4)
        fx:ring{
            pos = pool.pos + UP * 0.03,
            from = 0.1,
            to = HALF * 2.2,
            width = 0.5,
            life = 1.4,
            color = { 0.8, 2.4, 4, 1 },
            shader = "wave",
        }
        drop(0, 0, 0.3)
    end
end
--- The column grows, stands for a while and goes again
local function column()
    while true do
        tween(3, function(k)
            light:shade{ grown = k }
            light.power = 6 * k
        end)
        wait(3)
        tween(2, function(k)
            light:shade{ grown = 1 - k }
            light.power = 6 * (1 - k)
        end)
        wait(0.5)
    end
end
--- The stone burns down to its foot and is whole again
local function burn()
    local fire = fx:play("shader_ember", { pos = ash.pos + UP * 2.4, rate = 0 })
    while true do
        wait(1)
        fx:rate(fire, 1)
        tween(9, function(k)
            local height = lerp(2.9, 0.3, k)
            ash:shade{ height = height }
            fx:move(fire, ash.pos + UP * height)
        end)
        fx:rate(fire, 0)
        wait(2)
        ash:shade{} -- back to materials/shader.toml
    end
end

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 8, 4.2
    world.fade = 1
    for _, f in { rain, pulse, column, burn } do
        go(f)
    end
end

function tick(dt)
    -- Whoever stands beside the ice melts it, and it freezes again
    local near = smooth((3.4 - dist(flat(hero.pos), flat(ice.pos))) / 1.6)
    store.melt = damp(store.melt or 0, near, 1.2, dt)
    ice:shade{ melt = store.melt }

    if input:pressed("use") then
        store.ink = not store.ink
        world:screen("ink", if store.ink then 1 else 0, 1.2)
    end

    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
    else
        hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
        turn(hero, yaw_to(v3(), way), 480, dt)
    end
    camera.follow(hero, nil, dt)
end

function draw()
    local text = ui:key("use") .. (if store.ink then "  Colour" else "  Ink")
    ui:text(ui.width / 2, 1020, text, { size = 22, align = 0.5, shadow = 0.8 })
end
