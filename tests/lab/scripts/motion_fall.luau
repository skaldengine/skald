-- Falling and stumbling. Keys: attack = a blow to the chest that costs steps, heavy = falls forward, block = falls
-- backward, use = gets up.
local hero = world:find("hero")
local eye = v3(3.4, 1.5, 0.6)

local function ahead()
    return vector.create(-math.sin(math.rad(hero.yaw)), 0, -math.cos(math.rad(hero.yaw)))
end
-- A blow in Ns from the front, against the chest
function blow(strength, way)
    way = way or -ahead()
    hero:strike(hero:bone("chest") + UP * 0.1, way * strength, 0.4)
end
-- Topple in this direction. `more`: further options of e:fall
function topple(way, more)
    local o = table.clone(more or {})
    o.vel = o.vel or way * 2.2
    hero:fall(o)
end
-- Back to a place, upright, looking towards -z
function set_up(at, yaw)
    hero:stand()
    hero:teleport(at)
    hero.yaw = yaw or 0
    hero.vel = v3()
end
-- For pictures and films: where the camera stands, seen from the hero
function look_from(offset) eye = offset end

function tick()
    if input:pressed("attack") then blow(180) end
    if input:pressed("heavy") then topple(ahead()) end
    if input:pressed("block") then topple(-ahead()) end
    if input:pressed("use") then hero:rise() end
    cam.pos, cam.target = hero.pos + eye, hero.pos + UP * 0.8
end
