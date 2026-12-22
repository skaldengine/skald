-- Gehört zu scenes/start.toml. Die Engine ruft start(), tick(dt) und draw() auf, alle drei sind freiwillig.
-- Was es alles gibt: skald docs skripte
local camera = require("skald/camera")

local held, kristall = world:find("held"), world:find("kristall")
local heim = kristall.pos
local GEHEN, RENNEN = 1.9, 5.2
local zeigen = 0          -- wie deutlich der Hinweis zu lesen ist, 0 bis 1

function start()
    camera.yaw, camera.pitch, camera.dist = held.yaw, 10, 3.6
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function laufen(dt)
    -- Eingabe ist relativ zur Kamera: y = nach vorn, x = nach rechts
    local vorn = vector.normalize(flat(cam.target - cam.pos))
    local rechts = vector.cross(vorn, UP)
    local weg = vorn * input.y + rechts * input.x
    local kraft = math.min(vector.magnitude(weg), 1)
    if kraft < 0.1 then held.vel = v3(); return end
    held.vel = vector.normalize(weg) * kraft * (if input:down("sprint") then RENNEN else GEHEN)
    turn(held, yaw_to(v3(), weg), 480, dt)
end

function tick(dt)
    laufen(dt)
    camera.follow(held, nil, dt)
    -- Der Kristall schwebt und wird heller, wenn jemand kommt
    local nah = smooth((7 - dist(held.pos, heim)) / 5)
    kristall.pos = heim + UP * 0.07 * math.sin(time.now * 1.4)
    kristall.yaw = time.now * 25
    kristall.glow = damp(kristall.glow, 0.6 + 2.4 * nah + (store.beruehrt or 0) * 0.4, 3, dt)
    kristall.power = 5 + 9 * kristall.glow
    held:look(if nah > 0.3 then kristall else nil)
    zeigen = damp(zeigen, if dist(held.pos, heim) < 2.4 then 1 else 0, 8, dt)
    if zeigen > 0.5 and input:pressed("use") then
        store.beruehrt = math.min((store.beruehrt or 0) + 1, 5)      -- bleibt gespeichert
        cam:shake(0.15)
        fx:burst({ kind = "funke", pos = kristall.pos, count = 60, vel = UP * 1.5, spread = 3, size = 0.008, life = 0.9, gravity = 3, color = { 0.6, 3.0, 4.0, 1 } })
    end
end

function draw()
    if zeigen > 0.02 then
        local x, y, da = ui:project(heim + UP * 0.85)
        if da then ui:text(x, y, "E  Berühren", { size = 22, align = 0.5, color = { 0.85, 0.97, 1, zeigen }, shadow = 0.8 }) end
    end
end
