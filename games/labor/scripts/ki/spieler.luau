-- Der Eindringling: gehen, schleichen, rennen, zuschlagen, ausweichen
local camera = require("skald/camera")
local combat = require("skald/combat")
local M = { sneak = true, lock = nil }

local TEMPO = { schleichen = 1.15, gehen = 1.9, rennen = 5.2 }
local HIEBE = {
    { clip = "hieb1", damage = 17, poise = 14, stop = 0.055, shake = 0.22, turn = 540, sound = "treffer_held" },
    { clip = "hieb2", damage = 18, poise = 14, stop = 0.055, shake = 0.22, turn = 540, sound = "treffer_held" },
    { clip = "hieb3", damage = 30, poise = 26, stop = 0.095, shake = 0.45, turn = 360, sound = "treffer_held" },
}
local kette, h, f = 0, nil, nil

function M.start(e)
    h = e
    f = combat.fighter(e, { hp = 140, poise = 30, poise_regen = 12, team = "thief" })
    M.e, M.f = h, f
    M.set_sneak(true)
    return f
end
function M.set_sneak(on)
    M.sneak = on
    h:base(if on then "schleichen" elseif M.lock then "kampf" else "stand")
    h:profile({ team = "thief", noise = if on then 0.35 else 1, visible = if on then 0.6 else 1 })
end

-- Nächster lebender Gegner vor der Kamera
local function nearest()
    local best, d = nil, 12
    for _, o in combat.list do
        local k = dist(o.e.pos, h.pos)
        if o ~= f and not o:dead() and k < d then
            best, d = o.e, k
        end
    end
    return best
end

function M.tick(dt)
    if M.lock and (not M.lock.alive or combat.of(M.lock):dead() or dist(M.lock.pos, h.pos) > 16) then
        M.lock = nil
        h:base("stand")
    end
    f:update(dt, M.lock or nearest())
    if f:dead() then return end
    if input:pressed("walk") then M.set_sneak(not M.sneak) end
    if input:pressed("lock") then
        M.lock = if M.lock then nil else nearest()
        if M.lock then M.set_sneak(false) end
        h:base(if M.lock then "kampf" elseif M.sneak then "schleichen" else "stand")
    end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if input:pressed("dodge") and f:ready() then
        if amount > 0.1 then h.yaw = yaw_to(v3(), way) end
        audio:play("ausweichen", { pos = h.pos, vol = 0.7 })
        f:action("ausweichen", "ausweichen", { invuln = { 0.04, 0.4 } })
        return
    end
    if input:pressed("attack") and f:ready() then
        if M.sneak then M.set_sneak(false) end
        kette = if f.state == "angriff" then kette % #HIEBE + 1 else 1
        f:attack(HIEBE[kette])
        return
    end
    if f.state ~= "frei" then return end
    if amount < 0.1 then
        h.vel = v3()
        return
    end
    local fast = input:down("sprint")
    if fast and M.sneak then M.set_sneak(false) end
    local v = if fast then TEMPO.rennen elseif M.sneak then TEMPO.schleichen else TEMPO.gehen
    if M.lock and not fast then
        turn(h, yaw_to(h.pos, M.lock.pos), 420, dt)
        v = 2.4
    else
        turn(h, yaw_to(v3(), way), 520, dt)
    end
    h.vel = vector.normalize(way) * amount * v
end
function M.camera(dt) camera.follow(h, M.lock, dt) end

return M
