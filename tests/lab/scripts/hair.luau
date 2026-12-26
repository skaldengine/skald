-- Belongs to scenes/hair.toml. use = walk to the next one, attack = the same figures without groom, for comparison.
-- A gust comes every eight seconds, and the pony shakes itself now and then.
local pony, wolf, monk = world:find("pony"), world:find("wolf"), world:find("monk")
local COATS = {
    { pony, { quadruped_horse_fur = "hair_pony" } },
    { wolf, { quadruped_wolf_skin = "hair_wolf" } },
    { monk, { faces_head = "hair_forelock", faces_skin = "hair_down" } },
}
local VIEWS = {
    { v3(0.4, 1.55, -4.6), v3(-0.25, 1.0, 0.3), 45 },
    { v3(0.34, 1.74, -0.98), v3(0, 1.665, 0), 26 },
    { v3(-3.0, 1.75, -1.9), v3(-2.3, 1.35, 0.6), 38 },
    { v3(2.5, 1.0, -1.7), v3(1.8, 0.75, 0.3), 36 },
}
local calm = world.env.wind
hair = { view = 1, grown = true } -- the bot reads along

local function look(n)
    hair.view = n
    cam.pos, cam.target, cam.fov = VIEWS[n][1], VIEWS[n][2], VIEWS[n][3]
    cam:cut()
end
local function grow(on)
    hair.grown = on
    for _, c in COATS do
        c[1]:paint(if on then c[2] else {})
    end
end

function start()
    go(function()
        while true do
            wait(7)
            pony:play("neigh")
            wait(4)
            wolf:play("sniff")
            wait(5)
        end
    end)
end

function tick(dt)
    if input:pressed("use") then look(hair.view % #VIEWS + 1) end
    if input:pressed("attack") then grow(not hair.grown) end
    local t = time.now % 8
    local gust = math.clamp(t - 4, 0, 1) * math.clamp(7 - t, 0, 1)
    world.env.wind = calm + 1.1 * gust
end
