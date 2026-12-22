-- Drachenflug, Leib: jeder Punkt hängt an Federn hinter der Bahn oder an seiner Haltung, dazu Welle und Schräglage.
local rau = require("drachenflug/rauschen")
local norm, mag, cross, dot = vector.normalize, vector.magnitude, vector.cross, vector.dot
local sin, cos, atan2, floor, sqrt = math.sin, math.cos, math.atan2, math.floor, math.sqrt
local ZERO = v3(0, 0, 0)
local D = {}

-- Grundlage eines Punkts aus der Haltung: Ort, Richtung, Krümmung, waagerechter Kurs (hr = Kurs des Punkts davor)
local function aus_haltung(g, j, N, hr)
    local tan = norm(g[math.max(j - 1, 1)] - g[math.min(j + 1, N)] + v3(0, 0, 1e-5))
    local f = flat(tan)
    local h = if mag(f) > 0.3 then norm(f) else hr
    if dot(h, hr) < -0.2 and mag(f) < 0.6 then h = hr end
    return g[j], tan, ZERO, h
end

-- Dasselbe aus der Bahn, s Meter nach ihrem Anfang
local function aus_bahn(b, s)
    local i = clamp(floor(s), 1, #b.P - 1)
    local q = s - i
    local grund = lerp(b.P[i], b.P[i + 1], q)
    q = clamp(q, 0, 1)
    return grund, lerp(b.T[i], b.T[i + 1], q), lerp(b.K[i], b.K[i + 1], q), b.H[i]
end

-- Welle an der Stelle x (0 = Hals, 1 = Schwanzspitze): hoch und quer
function D:welle(x)
    local A = self.art
    if A.welle_fn then return A.welle_fn(self, x) end
    local k = (self.kopfnr - floor(x * A.laenge / A.wellentempo * 60) - 1) % 360 + 1
    local gr = A.welle * (0.14 + 0.86 * smooth(x * 2.6)) * (1 + 0.35 * x)
    return self.hoch[k] * gr, self.quer[k] * gr * A.seite
end

-- Gewicht: zwischen den Schulterblättern getragen, dahinter hängt er durch, umso mehr je langsamer
local function gewicht(d, x, tempo)
    return UP
        * (
            -9.81
            * d.art.sack
            * (0.16 + 0.30 * sin(clamp(x * 1.25, 0, 1) * math.pi))
            * (1.15 - 0.6 * math.min(tempo, 1))
            * (1 - 0.5 * d.schlag)
        )
end

-- Gibt die Punkte des Leibs und ihre Richtungen nach oben
function D:biege(dt, b)
    local A = self.art
    local N, L = A.punkte, A.laenge
    local o, ov, m, mv, r, rv, pts, ups = self.o, self.ov, self.m, self.mv, self.r, self.rv, {}, {}
    local halt = self.modus == "halt"
    local g = halt and self.ziel(self, self.t)
    local v, v2, zeit, w = self.v, self.v * self.v, self.uhr, self.weich
    local tempo = clamp(v / 45, 0, 1.3)
    local hr = self.kurs
    for j = 1, N do
        local x = (j - 1) / (N - 1)
        local grund, tan, kr, h
        if halt then
            grund, tan, kr, h = aus_haltung(g, j, N, hr)
            hr = h
        else
            grund, tan, kr, h = aus_bahn(b, self.s - x * L)
        end
        if j == 1 then
            self.kurs = h
            hr = h
        end
        local seit = cross(h, UP)
        local oben = norm(cross(seit, tan))
        -- Schwung: in der Kurve will der Leib geradeaus weiter
        local schwung = -kr * v2
        local we = lerp(A.fest[1], A.fest[2], sqrt(x))
        local dk = 2 * lerp(A.daempf[1], A.daempf[2], x) * we
        local tr = lerp(A.trag[1], A.trag[2], x)
        local boe = (seit * rau(self, zeit * 1.3 - x * 5, 1) + oben * rau(self, zeit * 1.6 - x * 6, 4))
            * (1.6 + 3.0 * tempo)
            * self.boen
            * (0.3 + 0.7 * x)
        local last = gewicht(self, x, tempo)
        local f = schwung * tr + boe + last - o[j] * (we * we) - ov[j] * dk
        ov[j] += f * dt
        o[j] += ov[j] * dt
        -- Übergang zwischen Bahn und Haltung klingt weich ab
        if m[j] ~= ZERO then
            mv[j] += (m[j] * (-w * w) - mv[j] * (2 * w)) * dt
            m[j] += mv[j] * dt
            if mag(m[j]) < 0.004 and mag(mv[j]) < 0.01 then
                m[j] = ZERO
                mv[j] = ZERO
            end
        end
        local wh, wq = self:welle(x)
        local ziel = grund + o[j] + m[j] + oben * wh + seit * wq
        if halt then
            ziel -= last / (we * we)
        end
        pts[j] = ziel
        -- Schräglage folgt der Kurve, vorn zuerst
        local quer = dot(kr, seit) * v2
        local rz = clamp(atan2(quer * 1.15, 9.81) * A.bank * self.bank, -1.35, 1.35)
            + self.rollen * (1 - x)
            - (wq * 0.10)
        local wr = lerp(A.roll[1], A.roll[2], x)
        rv[j] += ((rz - r[j]) * wr * wr - rv[j] * 1.15 * wr) * dt
        r[j] += rv[j] * dt
        ups[j] = oben * cos(r[j]) + seit * sin(r[j])
    end
    return pts, ups
end

return D
