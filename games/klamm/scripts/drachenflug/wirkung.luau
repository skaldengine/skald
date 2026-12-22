-- Drachenflug, Wirkung auf die Welt: Vorbeiflug, Sog um die Kamera, Spuren unter dem Leib und Dunst.
local M = require("drachenflug/kern")
local mag, norm, cross = vector.magnitude, vector.normalize, vector.cross
local floor = math.floor

-- Nächster Punkt des Leibs an der Kamera: Abstand, Nummer
local function naechster(d, k)
    local p = d.p
    local nah, wo = 1e9, 1
    for j = 1, d.art.punkte, 3 do
        local l = mag(p[j] - k)
        if l < nah then
            nah = l
            wo = j
        end
    end
    return nah, wo
end

-- Der Ton beginnt kurz vor dem nächsten Punkt
local function vorbeiflug(d, dt)
    local p, v = d.p, d.v
    local kopf = mag(p[1] - cam.pos)
    local anflug = (d.kopf_alt or kopf) - kopf
    d.kopf_alt = kopf
    if d.stumm > 0 then
        d.stumm -= dt
    end
    if kopf < 75 and v > 22 and d.stumm <= 0 and anflug > 0 and kopf < 14 + v * 0.55 then
        d.stumm = 5
        audio:play("drache_vorbei", {
            pos = p[1],
            vol = clamp(v / 60, 0.35, 1),
            pitch = d.art.stimme * lerp(0.82, 1.08, clamp(v / 75, 0, 1)),
            range = 170,
        })
    end
end

-- Laub und Halme, die der Sog um die Kamera hochreißt
local function sog(d, dt, druck, wo)
    if druck > 0.06 and rand() < druck * dt * 70 * M.wirkung then
        local q = cam.pos + v3(rand(-7, 7), 0, rand(-7, 7))
        q = v3(q.x, world:ground(q.x, q.z) + 0.15, q.z)
        local r = flat(norm(d.pv[wo] + v3(0, 0, 1e-4)))
        fx:burst {
            kind = "brocken",
            pos = q,
            count = 2,
            area = v3(1.5, 0.1, 1.5),
            vel = r * (d.v * 0.16) + UP * rand(2, 5),
            spread = 2.4,
            size = rand(0.012, 0.03),
            life = 2.6,
            gravity = 2.2,
            drag = 0.9,
            wind = 1.5,
            color = { rand(0.10, 0.22), rand(0.13, 0.2), 0.05, 1 },
        }
    end
end

-- Gischt und Ringe auf dem Wasser. q = Ort, r = Flugrichtung, seite = quer dazu, s = Stärke
local function gischt(d, dt, q, r, seite, s)
    local v = d.v
    if rand() < s * dt * 150 * M.wirkung then
        world:ripple(q + seite * rand(0, 2.5), rand(0.6, 1.5) * (0.6 + s), rand(0.8, 2) * s)
    end
    if rand() < s * s * dt * 130 * M.wirkung then
        fx:burst {
            kind = "staub",
            pos = q + seite * rand(0, 2),
            count = 3,
            area = v3(1, 0.1, 1),
            vel = r * v * 0.30 + seite * rand(2, 7) * s + UP * rand(3, 9) * s,
            spread = 2,
            size = 0.22,
            grow = 7,
            life = 1.3,
            gravity = 5,
            drag = 1.3,
            color = { 0.82, 0.9, 0.95, 0.20 },
        }
        fx:burst {
            kind = "brocken",
            pos = q + seite * rand(0, 2),
            count = 4,
            area = v3(0.8, 0, 0.8),
            vel = r * v * 0.25 + seite * rand(1, 6) + UP * rand(4, 9) * s,
            spread = 2,
            size = 0.02,
            life = 1.2,
            gravity = 9.8,
            drag = 0.3,
            color = { 0.8, 0.9, 0.95, 0.8 },
        }
    end
end

-- Staub und Furche an Land
local function furche(d, q, r, seite, s)
    local v = d.v
    fx:burst {
        kind = "staub",
        pos = q + seite * rand(0, 3),
        count = 3,
        area = v3(1.6, 0.1, 1.6),
        vel = r * v * 0.16 + seite * rand(2, 6) * s + UP * rand(0.5, 2),
        spread = 1.2,
        size = 0.5,
        grow = 6,
        life = 2.4,
        drag = 1.4,
        wind = 0.6,
        color = { 0.42, 0.36, 0.28, 0.11 },
    }
    fx:burst {
        kind = "brocken",
        pos = q,
        count = 2,
        area = v3(1.6, 0, 1.6),
        vel = r * v * 0.2 + seite * rand(1, 5) + UP * rand(2, 6) * s,
        spread = 1.5,
        size = rand(0.015, 0.04),
        life = 2,
        gravity = 5,
        drag = 0.7,
        color = { 0.13, 0.12, 0.06, 1 },
    }
end

-- Staub, Gischt und Furche unter dem Leib. Jedes Bild nur zwei Stellen prüfen
local function spuren(d, dt, wucht)
    local A, p = d.art, d.p
    for _ = 1, 2 do
        local j = floor(rand(1, A.punkte * 0.85))
        local q = p[j]
        local y = world:ground(q.x, q.z)
        local wa = world:water(q.x, q.z)
        local nass = wa and wa.y > y
        if nass then y = wa.y end
        local hoehe = q.y - y
        local reich = 9 + A.radius * 3
        if hoehe > reich or hoehe < -1 then continue end
        local s = clamp(1 - hoehe / reich, 0, 1) * wucht
        local r = norm(d.pv[j] + v3(0, 0, 1e-4))
        local seite = cross(r, UP) * (if rand() < 0.5 then -1 else 1)
        q = v3(q.x, y + 0.1, q.z)
        if nass then
            gischt(d, dt, q, r, seite, s)
        elseif rand() < s * dt * 90 * M.wirkung then
            furche(d, q, r, seite, s)
        end
    end
end

-- Dunst reißt an Schultern und Kamm ab, vor allem unter Kraft und in der Höhe
local function dunst(d, dt, nah)
    local A, p, v = d.art, d.p, d.v
    local neblig = clamp((p[1].y - 26) / 40, 0, 1) * 0.7 + 0.3 * clamp((v - 38) / 25, 0, 1)
    if nah < 170 and rand() < neblig * dt * 34 * M.wirkung * clamp(v / 30, 0, 1.5) then
        local j = floor(rand(2, A.punkte * 0.9))
        local q = p[j] + d.hoehen[j] * A.radius * rand(0.3, 1)
        fx:burst {
            kind = "staub",
            pos = q,
            count = 1,
            vel = d.pv[j] * 0.35,
            spread = 1.2,
            size = 0.6,
            grow = 8,
            life = 2.2,
            drag = 1.6,
            wind = 1,
            color = { 0.92, 0.95, 1, 0.055 },
        }
    end
end

return function(d, dt)
    local nah, wo = naechster(d, cam.pos)
    vorbeiflug(d, dt)
    d.nah = nah
    local wucht = clamp(d.v / 55, 0, 1.4) * d.art.radius ^ 0.5
    -- Beben und Windstoß, solange der Leib vorbeizieht
    local druck = clamp(1 - (nah - 3) / 42, 0, 1)
    druck = druck * druck * wucht
    if druck > 0.02 then
        M.beben(druck * 0.85)
        M.windstoss(druck * 5.5)
    end
    if M.wirkung <= 0 then return end
    sog(d, dt, druck, wo)
    if nah > 190 then return end
    spuren(d, dt, wucht)
    dunst(d, dt, nah)
end
