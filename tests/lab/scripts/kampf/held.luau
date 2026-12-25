-- Der Herausforderer: Schwert aus dem Stein, Hiebe, parieren, ausweichen, trinken
local combat = require("skald/combat")
local camera = require("skald/camera")
local S = require("kampf/stand")
local H = { traenke = 3, ziel = nil }
local h = S.held

local HIEBE = {
    { clip = "hieb1", damage = 17, poise = 12, stop = 0.055, shake = 0.22, turn = 540, sound = "treffer_held" },
    { clip = "hieb2", damage = 18, poise = 12, stop = 0.055, shake = 0.22, turn = 540, sound = "treffer_held" },
}
local SCHWER =
    { clip = "schwer", damage = 40, poise = 34, stop = 0.12, shake = 0.6, turn = 360, pitch = 0.8, sound = "stampfer" }
local kette = 0

function H.start() H.f = combat.fighter(h, { hp = 120, poise = 24, poise_regen = 12, team = "held" }) end

-- Die Waffe wechselt den Besitzer: aus dem Stein in die Hand
function H.nehmen(fertig)
    H.f.state, H.f.free = "scene", false
    h.vel = v3()
    h:look(nil)
    h.yaw = yaw_to(h.pos, S.stein.pos)
    h:play("nehmen", { fade = 0.2 })
    H.fertig = fertig
end
on("clip:greifen", function(ev)
    if ev.f ~= H.f then return end
    S.schwert:attach(h, "weapon")
    h:base("kampf")
    time:hitstop(0.08)
    audio:play("klirren", { pos = S.schwert.pos, vol = 0.8, pitch = 0.8 })
    fx:burst({
        kind = "sparks",
        pos = S.stein.pos + UP * 0.8,
        count = 60,
        vel = UP * 2,
        spread = 2,
        size = 0.005,
        life = 0.7,
        gravity = 6,
        color = { 2, 4, 8, 1 },
    })
    H.bewaffnet = true
end)
on("clip:free", function(ev)
    if ev.f ~= H.f or H.f.state ~= "scene" then return end
    H.f:reset()
    if H.fertig then H.fertig() end
    H.fertig = nil
end)

local function trinken()
    H.traenke -= 1
    H.f:heal(45)
    S.zaehl("getrunken")
    audio:play("heilen", { pos = h.pos, vol = 0.6 })
    fx:ring({ pos = h.pos, from = 0.2, to = 1.6, width = 0.4, life = 0.6, color = { 0.5, 2.2, 0.9, 1 } })
end

-- Aktionen, die nur mit freien Händen beginnen. Wahr, wenn eine begonnen hat
local function handeln(weg)
    local f = H.f
    if input:pressed("block") then
        -- Nur der Anfang der Abwehr wehrt ab: wer zu früh hebt, wird getroffen
        f:action("parade", "parade", { fade = 0.05, turn = 720, invuln = { 0.02, 0.26 } })
        return true
    elseif input:pressed("dodge") then
        if vector.magnitude(weg) > 0.1 then h.yaw = yaw_to(v3(), weg) end
        f:action("ausweichen", "ausweichen", { fade = 0.05, invuln = { 0.03, 0.42 } })
        audio:play("ausweichen", { pos = h.pos, vol = 0.7 })
        return true
    elseif input:pressed("attack") then
        kette = if f.state == "attack" then kette % #HIEBE + 1 else 1
        f:attack(HIEBE[kette])
        return true
    elseif input:pressed("heavy") then
        f:attack(SCHWER)
        return true
    end
    return false
end

function H.tick(dt)
    local f = H.f
    H.ziel = if S.ort == "kampf" then S.waechter else nil
    f:update(dt, H.ziel)
    if f:dead() then return end
    -- Trinken geht nebenher. Dieselbe Taste zieht das Schwert: dort wird sie verbraucht, sonst ginge ein Trank verloren
    if input:pressed("use") and H.traenke > 0 then trinken() end
    if f.state == "scene" then return end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local weg = ahead * input.y + vector.cross(ahead, UP) * input.x
    local k = math.min(vector.magnitude(weg), 1)
    if H.bewaffnet and f:ready() and handeln(weg) then return end
    if f.state ~= "free" then return end
    local rennt = input:down("sprint")
    h.vel = if k < 0.1 then v3() else vector.normalize(weg) * k * (if rennt then 5.2 elseif H.ziel then 2.6 else 1.9)
    if H.ziel and not rennt then
        turn(h, yaw_to(h.pos, H.ziel.pos), 480, dt)
    elseif k > 0.1 then
        turn(h, yaw_to(v3(), weg), 480, dt)
    end
end

function H.kamera(dt)
    camera.follow(h, H.ziel, dt)
    -- Erst nach camera.follow, das stellt die Kamera gerade
    S.kipp = damp(S.kipp, 0, 6, dt)
    cam.roll = S.kipp
end

return H
