-- 2D über das Netz: Ritter aus Knochen jagen dasselbe Irrlicht. Wer es fängt, bekommt einen Punkt, wer zuschlägt, wirft
-- andere zurück. Dasselbe Skript läuft auf dem Server und bei jedem Mitspieler.
local net = require("skald/net")
local platformer = require("skald/platformer")
local SET = {
    speed = 1.9,
    accel = 14,
    brake = 18,
    turn = 26,
    air_accel = 10,
    height = 1.15,
    dashes = 0,
    wall = false,
}
local TINTS = {
    { 1, 1, 1, 0 },
    { 0.45, 0.8, 1, 0.8 },
    { 1, 0.6, 0.5, 0.8 },
    { 0.65, 1, 0.55, 0.8 },
}
-- Hierhin zieht das Irrlicht der Reihe nach: am Boden, in Sprunghöhe, oben auf dem Sims
local SPOTS = { v2(4, 2), v2(8.5, 3.2), v2(17, 4.1), v2(10.5, 2), v2(2.5, 3.2) }
local LOW, HIGH = 0.58, 2.7
local lift, wisp = world:find("flach_lift"), world:find("flach_wisp")
local heroes, heads, spot, mine = {}, {}, 1, nil

-- ---------------- Nur wer entscheidet
net.on("join", function(p)
    p.figure = world:spawn({
        sprite = { image = "knochen/knight", order = 5 },
        pos = v2(4.5 + p.id * 1.1, 0.78),
        tint = TINTS[(p.id - 1) % #TINTS + 1],
        body = { kind = "mover", size = { 0.45, 1.65 }, step = 0.3 },
        tags = { "flach_knight" },
        light = { pos = { 0.2, 0.75, 0.8 }, color = { 1, 0.68, 0.34 }, power = 0.9, range = 3.5, shadow = false },
    })
end)
-- Unten warten, hinauf, oben warten, hinunter
local function lift_at(t)
    t = t % 9
    local k = if t < 2 then 0 elseif t < 4.5 then (t - 2) / 2.5 elseif t < 6.5 then 1 else 1 - (t - 6.5) / 2.5
    return v2(13, lerp(LOW, HIGH, smooth(k)))
end
local function catch()
    for _, p in net.players do
        local e = p.figure
        if e and vector.magnitude(e.pos + v2(0, 1.1) - wisp.pos) < 0.7 then
            e.net.wisps += 1
            net.send("flach_catch", p, wisp.pos)
            spot = spot % #SPOTS + 1
            wisp.pos = SPOTS[spot]
            return
        end
    end
end
local function strike(e, face)
    net.after(0.2, function()
        if not e.alive then return end
        for _, p in net.players do
            local o = p.figure
            local to = o and o ~= e and o.pos - e.pos
            if to and to.x * face > 0 and math.abs(to.x) < 1.3 and math.abs(to.y) < 1 then
                o.vel = v2(face * 4, 3.2)
            end
        end
    end)
end

-- ---------------- Überall
-- Kopf und freier Arm folgen dem Irrlicht, wenn es nah ist. Die anderen sehen beides
local function seek(e, face, dt)
    local h = heads[e] or { grip = 0, look = 0 }
    heads[e] = h
    local to = wisp.pos - e:bone("arm_l")
    local near = vector.magnitude(to) < 0.75 and to.x * face > -0.1
    h.grip = damp(h.grip, if near then 1 else 0, 7, dt)
    h.look = damp(h.look, if near then clamp(math.deg(math.atan2(to.y, math.abs(to.x))), -25, 25) else 0, 6, dt)
    e:turn("head", h.look)
    if h.grip < 0.02 then return e:reach("arm_l", nil) end
    local rest = e.pos + v2(0.22 * face, 0.75)
    e:reach("arm_l", lerp(rest, wisp.pos, smooth(h.grip)))
end
net.move(function(e, input, dt)
    if not heroes[e] then heroes[e] = net.keep(e, platformer.new(e, SET)) end
    local hero = heroes[e]
    hero:step(dt, platformer.input(input))
    if input:pressed("attack") then
        e:play("slash", { again = true })
        if net.server then strike(e, hero.face) end
    end
    if not net.again then seek(e, hero.face, dt) end
end)
net.on("flach_catch", function(_, _, at)
    fx:burst({
        kind = "sparks",
        pos = at,
        count = 40,
        spread = 2.2,
        size = 0.03,
        life = 0.6,
        gravity = 1,
        color = { 0.8, 3, 2.4, 1 },
    })
end)

function tick()
    if net.server then
        lift.pos = lift_at(time.now)
        catch()
    end
    local me = net.me and net.me.figure
    if me and me ~= mine then
        mine = me
        canvas.follow = me
        canvas:jump()
    end
end
function draw()
    for _, p in net.players do
        local e = p.figure
        if e then
            local x, y, seen = ui:project(e.smooth_pos + v2(0, 1.95))
            if seen then ui:text(x, y, `{p.name}  {e.net.wisps}`, { size = 18, align = 0.5, shadow = 1 }) end
        end
    end
end
