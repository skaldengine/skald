-- Zielen wie ein Mensch: erst nach einer Weile, erst daneben, dann genauer, mit Zittern und halb gezähmtem Rückstoß.
local arms = require("skald/arms")
local A = {}

-- Winkel vom Auge zu einem Punkt
local function angles(from, to)
    local d = to - from
    local l = math.max(vector.magnitude(d), 0.01)
    return yaw_to(from, to), math.deg(math.asin(clamp(d.y / l, -1, 1))), l
end
A.angles = angles

-- Welche Stelle des Gegners. Kopf oder Brust wird je Begegnung einmal gewählt
local function spot(b, foe)
    local low = foe.s.duck * 0.45
    local h = if b.high then 1.62 else 1.22
    return foe.e.pos + v3(0, (h - low) * foe.e.scale, 0)
end
-- Neuer Gegner: Er liegt erst einmal daneben
function A.meet(b)
    local l = b.l
    local a = rand(0, math.pi * 2)
    local n = l.error * rand(0.6, 1.3)
    b.off = v3(math.cos(a) * n, math.sin(a) * n * 0.6, 0)
    b.high = rand() < l.head
    b.wait = l.react * rand(0.8, 1.35) * (if b.calm < 1.5 then 0.55 else 1)
end

function A.step(b, c, dt)
    local s, l, foe = b.s, b.l, b.foe
    local eye = s:eye()
    local w = arms.now(s.arms)
    b.wait = math.max(0, (b.wait or 0) - dt)
    b.calm = if b.sees then 0 else b.calm + dt
    -- Der Fehler klingt ab, solange er den Gegner sieht
    b.off = b.off * math.exp(-(if b.sees and b.wait <= 0 then l.settle else 0) * dt)
    b.drift += dt
    local want, up, far
    b.error = 90
    if b.bolts then
        want, up = b.way, 0
    elseif foe and b.sees and b.wait <= 0 then
        local p = spot(b, foe)
        local d = vector.magnitude(p - eye)
        -- Vorhalten für fliegende Geschosse, nachhinken bei Strahlen
        local lead = -0.09 * (1 - l.recoil)
        if w and w.kind == "shot" then
            local t = d / math.max(w.shot.speed, 1)
            lead = t * lerp(0.5, 1, l.recoil)
            p += v3(0, 0.5 * w.shot.gravity * t * t, 0)
            if w.shot.blast then p -= v3(0, 1.0, 0) end
        end
        p += foe.e.vel * v3(lead, 0, lead)
        want, up, far = angles(eye, p)
        local n = l.shake * (1 + clamp(s:tempo() / 5, 0, 1) * 0.6) * (1 - 0.45 * s.arms.aim)
        local t = b.drift
        want += b.off.x + (math.sin(t * 2.3) + math.sin(t * 5.1 + 1)) * 0.5 * n
        up += b.off.y + (math.sin(t * 1.9 + 2) + math.sin(t * 4.3)) * 0.4 * n
        b.far = far
        local ry, rp = angles(eye, spot(b, foe))
        local a = s.arms
        b.error = math.sqrt(wrap(ry - b.yaw - a.rx) ^ 2 + (rp - b.pitch - a.ry) ^ 2)
        -- So groß ist der Gegner von hier aus, in Grad
        b.size = math.deg(math.atan(0.3 / math.max(far, 0.5)))
    elseif b.watch then
        want, up, far = angles(eye, b.watch)
        up = clamp(up, -35, 35)
    elseif b.way then
        want, up = b.way + math.sin(b.drift * 0.7) * 14, math.sin(b.drift * 0.5) * 3
    end
    if want then
        -- Schnell hin, dann weich ausrichten, nie schneller als die Hand
        local rate = if b.sees or b.bolts then 13 else 7
        local dy, dp = wrap(want - b.yaw), up - b.pitch
        local most = l.turn * dt * (if b.sees or b.bolts then 1 else 0.6)
        local k = 1 - math.exp(-rate * dt)
        b.yaw = (b.yaw + clamp(dy * k, -most, most)) % 360
        b.pitch = clamp(b.pitch + clamp(dp * k, -most, most), -80, 80)
    end
    c.yaw, c.pitch = b.yaw, b.pitch
    -- Gegen den Rückstoß ziehen
    local a = s.arms
    local k = 1 - math.exp(-l.recoil * 16 * dt)
    if a.ry > 0 or a.rx ~= 0 then c.pull = { a.rx * k * l.recoil, a.ry * k * l.recoil } end
end

return A
