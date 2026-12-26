-- Belongs to scenes/glass.toml: turns the gem, lets the ghost walk, makes the shield answer to hits and leaves blood.
local gem, shield, ghost = world:find("gem"), world:find("shield"), world:find("ghost")
local flame = world:find("flame")
local WAY = { v3(-3.6, 0, 4.6), v3(-3.6, 0, -5.5), v3(-2.9, 0, -7.2), v3(-3.6, 0, -5.5) }
local goal = 1

-- Something hits the shield: it flares up, sparks fly
local function hit()
    local dir = vector.normalize(v3(rand(-1, 1), rand(-0.1, 0.6), rand(0.2, 1)))
    shield.glow = 3.2
    fx:burst({ kind = "sparks", pos = shield.pos + dir * 0.55, count = 24,
        vel = dir * 1.6, spread = 1.4, size = 0.006 })
end
-- A wound that dries and disappears
local function bleed()
    local at = v3(rand(0.6, 1.3), 0.02, rand(1.1, 2.0))
    fx:decal({
        material = "glass_blood",
        pos = at,
        size = v3(0.5, 0.5, 0.3),
        spin = rand(0, 360),
        cell = math.floor(rand(0, 4)),
        life = 9,
        fade = 5,
        fade_in = 0.15,
    })
end

function start()
    -- Stands in the block of ice, whose collider would push it out
    world:find("frozen").solid = false
    go(function()
        while true do
            wait(rand(1.5, 3.5))
            hit()
        end
    end)
    go(function()
        while true do
            wait(4)
            bleed()
        end
    end)
end

function tick(dt)
    gem.yaw = time.now * 18
    -- The flame leans in the draught
    local t = time.now
    local lean = 4 * math.sin(t * 2.3) + 3 * math.sin(t * 5.9 + 1)
    local sway = 5 * math.sin(t * 1.7 + 2) + 2 * math.sin(t * 7.3)
    flame:rotate(0, lean, sway)
    shield.glow = damp(shield.glow, 0.6, 3, dt)
    if vector.magnitude(flat(WAY[goal] - ghost.pos)) < 0.25 then goal = goal % #WAY + 1 end
    local to = WAY[goal] - ghost.pos
    ghost.vel = vector.normalize(flat(to)) * 0.7
    turn(ghost, yaw_to(ghost.pos, WAY[goal]), 120, dt)
    -- It fades where the light of the windows falls on it
    ghost.dissolve = 0.12 + 0.12 * math.sin(time.now * 0.9)
end
