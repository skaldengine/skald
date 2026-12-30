-- Belongs to scenes/patchwork.toml: a world of many zones. E jumps to another part of it, where all zones have to be
-- there at once.
local COLUMNS, LINES, STEP = 12, 10, 120
ZONES = COLUMNS * LINES
visits = { 66, 120, 12, 109, 1 }
local next_visit = 1

function middle(k)
    local column, line = (k - 1) % COLUMNS, (k - 1) // COLUMNS
    local x, z = (column - (COLUMNS - 1) / 2) * STEP, (line - (LINES - 1) / 2) * STEP
    return v3(x, world:ground(x, z), z)
end
function jump(k)
    local p = middle(k)
    cam.pos, cam.target = p + v3(0, 30, -50), p
    cam:cut()
end
function tick()
    if input:pressed("use") then
        jump(visits[next_visit])
        next_visit = next_visit % #visits + 1
    end
end
