local combat = require("skald/combat")
local camera = require("skald/camera")
local S = require("fight/stand")
local H = { potions = 3, target = nil }
local h = S.hero

local BLOWS = {
    { clip = "swing1", damage = 17, poise = 12, stop = 0.055, shake = 0.22, turn = 540, sound = "hits_hero" },
    { clip = "swing2", damage = 18, poise = 12, stop = 0.055, shake = 0.22, turn = 540, sound = "hits_hero" },
}
local HEAVY =
    { clip = "heavy", damage = 40, poise = 34, stop = 0.12, shake = 0.6, turn = 360, pitch = 0.8, sound = "stomper" }
local chain = 0

function H.start() H.f = combat.fighter(h, { hp = 120, poise = 24, poise_regen = 12, team = "hero" }) end

function H.take(finished)
    H.f.state, H.f.free = "scene", false
    h.vel = v3()
    h:look(nil)
    h.yaw = yaw_to(h.pos, S.stone.pos)
    h:play("take", { fade = 0.2 })
    H.finished = finished
end
on("clip:grab", function(ev)
    if ev.f ~= H.f then return end
    S.sword:attach(h, "weapon")
    h:base("fight")
    time:hitstop(0.08)
    audio:play("clatter", { pos = S.sword.pos, vol = 0.8, pitch = 0.8 })
    fx:burst({
        kind = "sparks",
        pos = S.stone.pos + UP * 0.8,
        count = 60,
        vel = UP * 2,
        spread = 2,
        size = 0.005,
        life = 0.7,
        gravity = 6,
        color = { 2, 4, 8, 1 },
    })
    H.armed = true
end)
on("clip:free", function(ev)
    if ev.f ~= H.f or H.f.state ~= "scene" then return end
    H.f:reset()
    if H.finished then H.finished() end
    H.finished = nil
end)

local function drink()
    H.potions -= 1
    H.f:heal(45)
    S.count("drunk")
    audio:play("heal", { pos = h.pos, vol = 0.6 })
    fx:ring({ pos = h.pos, from = 0.2, to = 1.6, width = 0.4, life = 0.6, color = { 0.5, 2.2, 0.9, 1 } })
end

local function trade(way)
    local f = H.f
    if input:pressed("block") then
        f:action("parade", "parade", { fade = 0.05, turn = 720, invuln = { 0.02, 0.26 } })
        return true
    elseif input:pressed("dodge") then
        if vector.magnitude(way) > 0.1 then h.yaw = yaw_to(v3(), way) end
        f:action("dodge", "dodge", { fade = 0.05, invuln = { 0.03, 0.42 } })
        audio:play("dodge", { pos = h.pos, vol = 0.7 })
        return true
    elseif input:pressed("attack") then
        chain = if f.state == "attack" then chain % #BLOWS + 1 else 1
        f:attack(BLOWS[chain])
        return true
    elseif input:pressed("heavy") then
        f:attack(HEAVY)
        return true
    end
    return false
end

function H.tick(dt)
    local f = H.f
    H.target = if S.place == "fight" then S.watchman else nil
    f:update(dt, H.target)
    if f:dead() then return end
    if input:pressed("use") and H.potions > 0 then drink() end
    if f.state == "scene" then return end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local k = math.min(vector.magnitude(way), 1)
    if H.armed and f:ready() and trade(way) then return end
    if f.state ~= "free" then return end
    local runs = input:down("sprint")
    h.vel = if k < 0.1 then v3() else vector.normalize(way) * k * (if runs then 5.2 elseif H.target then 2.6 else 1.9)
    if H.target and not runs then
        turn(h, yaw_to(h.pos, H.target.pos), 480, dt)
    elseif k > 0.1 then
        turn(h, yaw_to(v3(), way), 480, dt)
    end
end

function H.camera(dt)
    camera.follow(h, H.target, dt)
    S.tilt = damp(S.tilt, 0, 6, dt)
    cam.roll = S.tilt
end

return H
