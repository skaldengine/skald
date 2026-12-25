-- 2D: Figuren aus Teilen an Knochen. Bewegungen drehen die Knochen, das Skript legt Blick, Griff und Standbein darüber.
local hero = require("skald/platformer").new(world:find("hero"), {
    speed = 1.6,
    accel = 12,
    brake = 16,
    turn = 24,
    height = 0.9,
    dashes = 0,
    wall = false,
})
local who = hero.who
local wisp, guard, ghost = world:find("wisp"), world:find("guard"), world:find("ghost")
local home, grip, look, way = wisp.pos, 0, 0, 1
local NEAR = 0.75 -- m von der Schulter, ab hier greift er danach

-- Fuß auf den Stein, Schild statt Laterne, Visier zu
local function dress()
    guard:play("idle")
    guard:play("breathe")
    guard:part("lantern", false)
    guard:part("shield", "shield")
    guard:part("head", "visor")
    guard:turn("arm_r", 14)
    guard:turn("head", -6)
    -- Der Knöchel sitzt 10 Punkte über der Sohle
    guard:reach("leg_r", guard.pos + v2(-0.34, 0.2 + 10 / 110))
    guard:turn("foot_r", -11)
end

function start()
    store.steps, store.swings, store.slashed = 0, 0, false
    dress()
    ghost:play("breathe")
end

on("anim", function(e)
    if e.who ~= who then return end
    if e.name == "step" then store.steps += 1 end
    if e.name == "swish" then
        store.swings += 1
        fx:burst({
            kind = "sparks",
            pos = who:bone("sword") + v2(0.5 * hero.face, 0.1),
            count = 8,
            spread = 1.4,
            size = 0.02,
            life = 0.35,
            gravity = 4,
            color = { 3, 2.2, 1.2, 1 },
        })
    end
end)
on("done", function(e)
    if e.who == who and e.clip == "slash" then store.slashed = true end
end)

-- Kopf und freier Arm folgen dem Irrlicht, solange es nah genug ist
local function seek(dt)
    wisp.pos = home + v2(math.sin(time.now * 1.1) * 0.03, math.sin(time.now * 1.7) * 0.04)
    local to = wisp.pos - who:bone("arm_l")
    local near = vector.magnitude(to) < NEAR and to.x * hero.face > -0.1
    grip = damp(grip, if near then 1 else 0, 7, dt)
    look = damp(look, if near then clamp(math.deg(math.atan2(to.y, math.abs(to.x))), -25, 25) else 0, 6, dt)
    who:turn("head", look)
    if grip < 0.02 then return who:reach("arm_l", nil) end
    -- Von dort, wo die Hand hängt, zum Licht und zurück
    local rest = who.pos + v2(0.22 * hero.face, 0.75)
    who:reach("arm_l", lerp(rest, wisp.pos, smooth(grip)))
end

function tick(dt)
    hero:step(dt)
    if input:pressed("attack") then who:play("slash", { again = true }) end
    seek(dt)
    -- Der Geist geht hinten auf und ab
    if ghost.pos.x > 9.4 then way = -1 end
    if ghost.pos.x < 5.6 then way = 1 end
    ghost.flip = way < 0
    ghost.pos += v2(way * 1.5 * dt, 0)
end
