-- Belongs to scenes/augen.toml, the gallery of mistakes. The mistakes that need movement happen here.
local camera = require("skald/camera")

local hero, skater = world:find("hero"), world:find("bad_skater")
local from = skater.pos

-- What `skald inspect` must report here: name of the thing -> kind
EXPECTED = {
    bad_floating = "floats",
    bad_sunk = "sunk",
    bad_doubled = "doubled",
    bad_buried = "overlaps",
    bad_plane = "z_fighting",
    bad_open = "hole",
    bad_ghost = "no_collider",
    bad_unreachable = "unreachable",
    bad_repeats = "repeats",
    bad_blurry = "blurry",
    bad_stuck = "stuck",
    bad_skater = "slides",
    bad_carried = "floats",
}

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 12, 5
end

function tick(dt)
    -- Pushed sideways without taking a step
    skater.pos = from + v3(math.sin(time.now * 1.5) * 1.2, 0, 0)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    hero.vel = way * (if input:down("sprint") then 5.2 else 1.9)
    if vector.magnitude(way) > 0.1 then turn(hero, yaw_to(v3(), way), 480, dt) end
end
