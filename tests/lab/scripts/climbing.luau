-- Belongs to scenes/climbing.toml. Everything on walls, ropes and in the water comes from skald/traverse, the script
-- only walks, and says what the next obstacle wants.
local camera = require("skald/camera")
local traverse = require("skald/traverse")

local hero = world:find("hero")
local WALK, RUN = 1.9, 5.2
local body = traverse.new(hero, { rope = "climbing_leash", hook = 13 })
local hurt, shown, told = 0, 0, ""

-- Where the course explains itself: place, radius, text
local SIGNS = {
    { v3(0, 0, 20.5), 2.6, "Run into the wall, or {jump}  Vault" },
    { v3(0, 2, 8), 2.6, "Run and {jump}  Over the river" },
    { v3(0, 2, -0.8), 2.4, "{jump}  Reach for the ledge" },
    { v3(-10, 5.9, -7.6), 2.2, "{jump}  Climb the pale rock" },
    { v3(-7.4, 11.4, -11.4), 1.8, "{use}  Down the ladder" },
    { v3(-3.6, 7.4, -11.5), 2.0, "Run and {jump}  Catch the rope" },
    { v3(11, 6.6, -9), 1.6, "{use}  Down the rope" },
    { v3(12.6, 1.9, 29.5), 2.6, "{use}  Throw the hook" },
}
local HELP = {
    hang = "{jump}  Up or across    {dodge}  Let go",
    climb = "{jump}  Leap    {dodge}  Let go",
    ladder = "{sprint}  Slide",
    rope = "{sprint}  Swing    {jump}  Jump off",
    rappel = "{jump}  Push off    {use}  Let go",
    swim = "{dodge}  Dive",
    dive = "{jump}  Up    {dodge}  Down",
}
local KEYS = { jump = "CTRL", use = "E", dodge = "SPACE", sprint = "SHIFT" }
local PAD = { jump = "A", use = "LB", dodge = "B", sprint = "LT" }

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 8, 4.4
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

on("fall", function(ev) hurt = math.max(hurt, ev.damage / 60) end)
on("drowning", function(ev) hurt = math.max(hurt, 0.5) end)

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 540, dt)
end

function tick(dt)
    if not body:control(dt) then walk(dt) end
    body:camera(nil, dt)
    hurt = damp(hurt, 0, 1.2, dt)
    local text = HELP[body.mode]
    if body.mode == "foot" then
        for _, s in SIGNS do
            if dist(hero.pos, s[1]) < s[2] then text = s[3] end
        end
    end
    if text then told = text end
    shown = damp(shown, if text then 1 else 0, 7, dt)
end

function draw()
    body:draw()
    if hurt > 0.02 then ui:rect(0, 0, ui.width, 1080, { 0.5, 0.02, 0, math.min(hurt, 1) * 0.35 }) end
    if shown > 0.02 then
        local text = string.gsub(told, "{(%a+)}", if input.pad then PAD else KEYS)
        local style = { size = 22, align = 0.5, color = { 1, 0.95, 0.85, shown }, shadow = 0.8 }
        ui:text(ui.width / 2, 1080 - 90, text, style)
    end
end
