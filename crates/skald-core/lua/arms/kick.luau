-- Was Schüsse und Haltung mit einer Waffe machen: Rückstoß nach Muster, Streuung nach Stand, Gang und Sprung.
-- `a` ist der Zustand aus `skald/arms/gun`, `w` die Waffe, `b` der Körper: { speed, grounded, crouch, runs }
local K = {}

-- Zahl von 0 bis 1 aus drei Nummern
function K.luck(seed, n, k)
    local h = bit32.bxor(seed * 73856093 % 4294967296, n * 19349663 % 4294967296, k * 83492791 % 4294967296)
    h = bit32.bxor(h, bit32.rshift(h, 15))
    h = (bit32.band(h, 0xffff) * 0x2c1b3c6d % 4294967296 + bit32.lshift(bit32.rshift(h, 16) * 0x3c6d, 16)) % 4294967296
    h = bit32.bxor(h, bit32.rshift(h, 12))
    h = (bit32.band(h, 0xffff) * 0x297a2d39 % 4294967296 + bit32.lshift(bit32.rshift(h, 16) * 0x2d39, 16)) % 4294967296
    return bit32.bxor(h, bit32.rshift(h, 15)) / 4294967296
end

-- Kein Rückstoß, keine Unruhe. `rx`, `ry` ist er jetzt, `kx`, `ky` kommt noch in `rise` Sekunden. `loose` ist die
-- Unruhe nach Rennen und Aufkommen, `flew` die Zeit in der Luft
function K.rest(a)
    a.rx, a.ry, a.kx, a.ky, a.rise = 0, 0, 0, 0, 0
    a.bloom, a.n, a.loose, a.flew = 0, 0, 0, 0
end

-- Streuung gerade jetzt in Grad
function K.spread(a, w, b)
    local s = w.spread
    local d = lerp(s.hip, s.aim, smooth(a.aim)) + s.move * clamp((b.speed or 0) / 5.5, 0, 1) * lerp(1, 0.45, a.aim)
    if b.grounded == false then d += s.air end
    if b.crouch then d *= s.crouch end
    return d + a.bloom + a.loose
end
-- Was die Bewegung hinterlässt: Wer eben noch rannte oder gerade aufkommt, zielt erst wieder ruhig
function K.body(a, w, b, dt)
    local s = w.spread
    a.bloom = math.max(0, a.bloom - s.settle * dt)
    a.loose = math.max(0, a.loose - s.settle * dt)
    if b.runs then a.loose = math.max(a.loose, s.run) end
    if b.grounded == false then
        a.flew += dt
        return
    end
    -- Eine Stufe herunter zählt nicht
    if a.flew > 0.25 then a.loose = math.max(a.loose, s.land * clamp(a.flew / 0.6, 0, 1)) end
    a.flew = 0
end

-- Stoß des n-ten Schusses einer Reihe. Nach dem Ende kommen die letzten `again` immer wieder
function K.step(r, n)
    local all = #r.pattern
    if n <= all then return r.pattern[n] end
    local again = clamp(math.floor(r.again), 1, all)
    return r.pattern[all - again + 1 + (n - all - 1) % again]
end
-- Der Rest des letzten Stoßes, sofort. Vor jedem Schuss, damit er dort sitzt, wo ihn das Muster haben will
function K.whole(a)
    a.rx, a.ry = a.rx + a.kx, a.ry + a.ky
    a.kx, a.ky, a.rise = 0, 0, 0
end
function K.shot(a, w, b)
    local r = w.recoil
    if a.since > r.rest + 60 / w.rate then a.n = 0 end
    a.n += 1
    local k = K.step(r, a.n)
    local f = lerp(1, r.aim, a.aim) * (if b.crouch then r.crouch else 1)
    local size = math.max(math.abs(k[1]), math.abs(k[2])) * r.random
    local side = (K.luck(a.seed, a.shots, 101) * 2 - 1) * size
    local up = (K.luck(a.seed, a.shots, 102) * 2 - 1) * size
    -- [rechts, hoch]. Nach rechts wird yaw kleiner
    a.kx -= (k[1] + side) * f
    a.ky += (k[2] + up) * f
    a.rise = math.min(r.rise, 60 / w.rate)
    if a.rise <= 0 then K.whole(a) end
    a.bloom = math.min(a.bloom + w.spread.shot, w.spread.most)
end
-- Steigen, vom Spieler heruntergezogen werden, zurückkehren
function K.settle(a, w, pull, dt)
    if a.rise > 0 then
        local k = math.min(1, dt / a.rise)
        a.rx, a.ry = a.rx + a.kx * k, a.ry + a.ky * k
        a.kx, a.ky, a.rise = a.kx * (1 - k), a.ky * (1 - k), a.rise - dt
    end
    -- Was der Spieler schon herunterzieht, muss nicht mehr von selbst zurück
    if pull then
        a.rx, a.ry = a.rx - pull[1], math.max(0, a.ry - pull[2])
    end
    if a.since > 60 / w.rate + 0.03 then
        local k = math.exp(-w.recoil.back * dt)
        a.rx, a.ry = a.rx * k, a.ry * k
    end
end

return K
