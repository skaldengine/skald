-- Belongs to scenes/flat_world.toml: a painted figure walks around a gate made of stone.
local walker = world:find("walker")
local MID = v3(0, 0, 12.6)

function tick(dt)
    local a = time.now * 0.6
    local x, z = MID.x + math.cos(a) * 2.6, MID.z + math.sin(a) * 2.6
    local p = v3(x, world:ground(x, z), z)
    -- To which side is it walking, seen from the camera?
    local look, way = cam.target - cam.pos, p - walker.pos
    walker.flip = way.z * look.x - way.x * look.z < 0
    walker.pos = p
end
