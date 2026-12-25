-- Choosing among clips. Keys: move, dodge = towards the stick, attack = a slash that lands 1.6 m ahead, heavy = a blow
-- from the front, block = one from behind, jump = up the terrace.
local hero = world:find("hero")
local eye = v3(3.4, 1.5, 2.2)
-- Where the bot sends the hero, m/s. nil: the stick decides
local walk_to = nil

function head_for(way) walk_to = way end

function start() hero:traverse({}) end

function ahead() return vector.create(-math.sin(math.rad(hero.yaw)), 0, -math.cos(math.rad(hero.yaw))) end
-- Back to a place, upright, looking towards -z
function set_up(at)
    hero:release()
    hero:stop(0)
    hero:teleport(at, 0)
    hero.vel, walk_to = v3(), nil
end
-- A blow in Ns against the chest, `way` is where it pushes
function blow(ns, way) return hero:hit(hero:bone("chest") - way * 0.12, way * ns) end

function tick(dt)
    local view = vector.normalize(flat(cam.target - cam.pos))
    local way = view * input.y + vector.cross(view, UP) * input.x
    local to = walk_to or way * 4
    local moves = vector.magnitude(to) > 0.1
    local dir = if moves then vector.normalize(to) else ahead()
    if moves and not hero.clip then turn(hero, yaw_to(v3(), to), 500, dt) end
    hero.vel = to
    hero:steer({ x = 0, y = if moves then 1 else 0, view = dir, jump = input:pressed("jump") })
    if input:pressed("dodge") then hero:act("dodge", { way = dir * if moves then 2.4 else -2.4 }) end
    if input:pressed("attack") then hero:act("slash", { to = hero.pos + ahead() * 1.6, ["until"] = "on" }) end
    if input:pressed("heavy") then blow(70, -ahead()) end
    if input:pressed("block") then blow(70, ahead()) end
    cam.pos, cam.target = hero.pos + eye, hero.pos + UP * 0.9
end
