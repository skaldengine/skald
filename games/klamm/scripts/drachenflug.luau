-- Drachen mit Masse. Der Kopf fliegt eine Bahn, die Geschwindigkeit kommt aus Kraft, Gefälle und Luftwiderstand, der Leib hängt an Federn dahinter:
-- er wird aus Kurven getragen, sackt durch und fängt sich, der Schwanz peitscht nach. Schubwellen laufen vom Hals nach hinten, so stark wie die Kraft, die gerade gebraucht wird.
--   local flug = require("drachenflug")
--   local d = flug.neu(wesen, { v = 40 }); d:fliege({ v3(…), { v3(…), 60 }, { v3(…), 45, ruf = f } }, { neu = true }); function tick(dt) flug.update(dt) end
-- Wegpunkt: Ort, Wunschgeschwindigkeit, ruf = Funktion beim Überfliegen. d.nachschub(d) wird gerufen, bevor die Bahn endet.
-- d:halte(ziel) legt den Leib in eine Haltung, ziel(d, t) gibt Punkte vom Kopf zum Schwanz. d.p sind die Punkte des Leibs, d.v das Tempo, d.kraft 0…1.
local M = { liste = {}, wirkung = 1 }
local D = {}; D.__index = D
local mag, norm, cross, dot = vector.magnitude, vector.normalize, vector.cross, vector.dot
local sin, cos, atan2, floor, exp, sqrt = math.sin, math.cos, math.atan2, math.floor, math.exp, math.sqrt
local ZERO = v3(0, 0, 0)

-- Maße und Eigenschaften der weißen Schlange. Andere Arten übergeben eine eigene Tabelle (siehe lindwurm.luau).
M.SCHLANGE = {
    laenge = 41.6, punkte = 38, kopf = "head", kiefer = "jaw", maul = 34, kopflang = 3.2, schlund = { 2.6, -0.72 }, radius = 1.15,
    schub = 15, takt = { 0.32, 0.50 }, welle = 2.5, wellentempo = 11, seite = 0.8,
    fest = { 7.0, 2.3 }, daempf = { 0.62, 0.34 }, trag = { 0.30, 0.62 }, sack = 1.0, roll = { 5.2, 2.3 }, bank = 1,
    beine = { { "leg_fl", -1, 0.17 }, { "leg_fr", 1, 0.17 }, { "leg_hl", -1, 0.55 }, { "leg_hr", 1, 0.55 } }, stimme = 1,
}

-- ---------------------------------------------------------------- Linien
-- Weicher Zug durch Punkte, alle `ds` Meter ein Ort
local function zug(c, ds)
    local n, roh = #c, {}
    local at = function(i) if i < 1 then return c[1] * 2 - c[2] elseif i > n then return c[n] * 2 - c[n - 1] end return c[i] end
    for i = 1, n - 1 do
        local a, b, e, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        -- Tangenten nach Abständen gewichtet, sonst überschießt die Kurve bei ungleichen Wegpunkten
        local l0, l1, l2 = math.max(mag(b - a), 0.1), math.max(mag(e - b), 0.1), math.max(mag(d - e), 0.1)
        local m0 = ((b - a) / l0 * l1 + (e - b) / l1 * l0) / (l0 + l1) * l1
        local m1 = ((e - b) / l1 * l2 + (d - e) / l2 * l1) / (l1 + l2) * l1
        local k = math.max(4, math.ceil(l1 / (ds * 0.5)))
        for j = 0, if i == n - 1 then k else k - 1 do
            local t = j / k; local t2, t3 = t * t, t * t * t
            roh[#roh + 1] = b * (2 * t3 - 3 * t2 + 1) + m0 * (t3 - 2 * t2 + t) + e * (3 * t2 - 2 * t3) + m1 * (t3 - t2)
        end
    end
    local aus, rest = { roh[1] }, ds
    for i = 2, #roh do
        local a, b = roh[i - 1], roh[i]; local l = mag(b - a); local s = rest
        while s <= l do aus[#aus + 1] = a + (b - a) * (s / l); s += ds end
        rest = s - l
    end
    return aus
end
-- Haltung aus wenigen Stützpunkten: `n` Orte im gleichen Abstand, zusammen `laenge` lang
function M.haltung(c, laenge, n)
    local st = laenge / (n - 1); local a = zug(c, st)
    while #a < n do local m = #a; a[m + 1] = a[m] + (a[m] - a[m - 1]) end
    for i = #a, n + 1, -1 do a[i] = nil end
    return a
end
-- Richtung, Krümmung und waagerechter Kurs je Meter
local function vermessen(b, ab)
    local P, n = b.P, #b.P
    for i = ab, n do
        local p, q, r = P[i], P[math.min(i + 2, n)], P[math.max(i - 2, 1)]
        local t = norm(q - r + v3(0, 0, 1e-5)); b.T[i] = t
        b.K[i] = if i > 2 and i < n - 1 then (q + r - p * 2) / 4 else ZERO
        local f = flat(t); b.H[i] = if mag(f) > 0.3 or i == 1 then norm(f + v3(0, 0, 1e-5)) else b.H[i - 1]
    end
end

-- ---------------------------------------------------------------- Bahn
local function ort(w) return if type(w) == "table" then w[1] or w.ort else w end
function D:fliege(w, o)
    o = o or {}
    local L = self.art.laenge; local alt, b = self.bahn, { P = {}, T = {}, K = {}, H = {}, V = {}, rufe = {} }
    local c, start = {}, 1
    if o.neu or not self.p then
        -- Auftauchen: der Leib liegt gerade hinter dem ersten Punkt
        local a, z = ort(w[1]), ort(w[2]); local r = norm(a - z)
        for i = math.ceil(L) + 8, 1, -1 do b.P[#b.P + 1] = a + r * i end
        for _, x in w do c[#c + 1] = ort(x) end
        self.s, self.p = #b.P, nil
    elseif self.modus == "bahn" then
        local i1 = floor(self.s) + 2
        for i = math.max(1, i1 - math.ceil(L) - 8), i1 do b.P[#b.P + 1] = alt.P[math.min(i, #alt.P)] end
        self.s -= math.max(1, i1 - math.ceil(L) - 8) - 1
        c[1] = b.P[#b.P]
    else
        -- Aus einer Haltung heraus: der Leib selbst ist die Bahn
        local r = {}; for i = #self.p, 1, -1 do r[#r + 1] = self.p[i] end
        local a = r[1] * 2 - r[2]; table.insert(r, 1, a + (a - r[1]) * 6)
        b.P = zug(r, 1); self.s = #b.P; c[1] = b.P[#b.P]
        for j = 1, #self.p do self.m[j] = ZERO; self.mv[j] = self.pv[j] * 0.6 end
    end
    if not o.neu then
        for _, x in w do c[#c + 1] = ort(x) end
        start = #b.P
        -- Erst ein Stück in der alten Richtung weiter, dann einlenken
        local r = norm(b.P[#b.P] - b.P[#b.P - 3]); local l = mag(c[2] - c[1])
        if l > 24 then table.insert(c, 2, c[1] + r * math.min(l * 0.28, 16)) end
    end
    local vorne = #b.P
    for i, p in zug(c, 1) do if i > 1 or o.neu then b.P[#b.P + 1] = p end end
    -- Ecken der Krümmung glätten
    local P, n = b.P, #b.P
    for _ = 1, 3 do
        local g = {}; for i = math.max(start - 3, 4), n - 3 do g[i] = (P[i - 3] + P[i - 2] + P[i - 1] + P[i] + P[i + 1] + P[i + 2] + P[i + 3]) / 7 end
        for i, p in g do P[i] = p end
    end
    vermessen(b, 1)
    -- Wunschtempo und Rufe an die Meter der Bahn hängen
    local k, letzt = math.max(vorne, 1), self.v0
    for _, x in w do
        if type(x) ~= "table" then continue end
        local z, best, bi = ort(x), 1e9, k
        for i = k, n do local l = mag(P[i] - z); if l < best then best = l; bi = i elseif l > best + 60 then break end end
        if x[2] then table.insert(b.V, { bi, x[2] }) end
        if x.ruf then table.insert(b.rufe, { bi, x.ruf }) end
        k = bi
    end
    if o.v then self.v0 = o.v; if o.neu then self.v = o.v end end
    if o.neu and b.V[1] and not o.v then self.v = b.V[1][2] end
    self.bahn, self.modus, self.t, self.gemeldet = b, "bahn", 0, false
    if not self.p then
        self.p, self.hoehen = {}, table.create(self.art.punkte, UP)
        for j = 1, self.art.punkte do self.p[j] = b.P[math.max(1, floor(self.s - (j - 1) / (self.art.punkte - 1) * L))]; self.pv[j] = b.T[math.max(1, self.s)] * self.v end
    end
    return self
end
-- Wie weit ist es auf der Bahn noch bis zum Ende, in Metern
function D:rest() return if self.modus == "bahn" then #self.bahn.P - self.s else 0 end
function D:halte(ziel, o)
    o = o or {}
    self.ziel, self.modus, self.t, self.weich = ziel, "halt", 0, o.weich or 2.2
    local g = ziel(self, 0)
    if self.p then for j, p in self.p do self.m[j] = p - g[j] - self.o[j]; self.mv[j] = self.pv[j] end end
    return self
end

-- ---------------------------------------------------------------- Bewegung
local function wert(b, f, s) local n = #b.P; local i = clamp(floor(s), 1, n - 1); return lerp(b[f][i], b[f][i + 1], clamp(s - i, -40, 40)) end
local function wunsch(d, s)
    local V, a = d.bahn.V, nil
    if #V == 0 then return d.v0 end
    for _, x in V do
        if x[1] >= s then if not a then return x[2] end return lerp(a[2], x[2], (s - a[1]) / math.max(x[1] - a[1], 1)) end
        a = x
    end
    return a[2]
end
-- Rauschen aus Sinuswellen, je Drache versetzt
local function rau(d, t, k) t += d.saat; return sin(t * 1.0 + k) * 0.5 + sin(t * 2.31 + k * 2.7) * 0.3 + sin(t * 4.7 + k * 1.3) * 0.2 end

function D:schritt(dt)
    local A, e, b = self.art, self.e, self.bahn
    local N, L = A.punkte, A.laenge
    self.t += dt; self.uhr += dt
    -- ---- Tempo aus Kraft, Gefälle und Luft
    local kraft = 0
    if self.modus == "bahn" then
        local s = self.s; local t = wert(b, "T", math.min(s, #b.P)); local vw = wunsch(self, s + self.v * 0.7) * self.eile
        local luft, hang = 4.5 * (self.v / 60) ^ 2, 9.81 * 0.72 * t.y
        local will = (vw - self.v) * 1.1 + luft + hang
        local schub = clamp(will, 0, A.schub); kraft = schub / A.schub
        local bremse = clamp(will, -9, 0)
        -- Schub kommt in Stößen: der Drache schiebt sich voran und gleitet dazwischen
        self.v = math.max(self.v + (schub * (1 + 0.55 * sin(self.phase + 0.9)) + bremse - luft - hang) * dt, 4)
        self.bremst = -bremse / 9
        self.s += self.v * dt
        for i = #b.rufe, 1, -1 do if self.s >= b.rufe[i][1] then local f = b.rufe[i][2]; table.remove(b.rufe, i); f(self) end end
        if self.nachschub and not self.gemeldet and self:rest() < math.max(self.v * 1.6, 30) then self.gemeldet = true; self.nachschub(self); b = self.bahn end
    else
        self.v = damp(self.v, 0, 1.5, dt); kraft = self.schwebe; self.bremst = 0
    end
    self.kraft = damp(self.kraft, kraft, if kraft > self.kraft then 3.2 else 1.1, dt)
    if A.vor then A.vor(self, dt) end
    -- ---- Schubwelle: der Hals gibt sie vor, der Leib macht sie später nach
    local K = self.kraft
    -- Bei wenig Bedarf zwei Stöße, dann gleiten
    if K < 0.42 then self.stoss += dt * A.takt[1]; if self.stoss % 2.6 > 1.35 then K *= 0.25 end end
    self.schlag = damp(self.schlag, 0.50 + 0.75 * K, 1.8, dt)
    local vorher = self.phase
    self.phase += 2 * math.pi * lerp(A.takt[1], A.takt[2], K) * dt
    if A.stoss and floor(vorher / 6.2832) ~= floor(self.phase / 6.2832) then A.stoss(self, self.schlag) end
    local ph = self.phase
    self.puffer += dt
    while self.puffer >= 1 / 60 do
        self.puffer -= 1 / 60; self.kopfnr = self.kopfnr % 360 + 1
        self.hoch[self.kopfnr] = sin(ph + 0.45 * sin(ph)) * self.schlag; self.quer[self.kopfnr] = sin(ph * 0.5 + 0.8) * (0.35 + 0.65 * self.schlag)
    end
    -- ---- Leib
    local p, o, ov, m, mv, r, rv, pts, ups = self.p or {}, self.o, self.ov, self.m, self.mv, self.r, self.rv, {}, {}
    local halt = self.modus == "halt"; local g = halt and self.ziel(self, self.t)
    local v, v2, zeit, w = self.v, self.v * self.v, self.uhr, self.weich
    local tempo = clamp(v / 45, 0, 1.3)
    local hr = self.kurs
    for j = 1, N do
        local x = (j - 1) / (N - 1)
        local grund, tan, kr, h
        if halt then
            grund = g[j]; tan = norm(g[math.max(j - 1, 1)] - g[math.min(j + 1, N)] + v3(0, 0, 1e-5)); kr = ZERO
            local f = flat(tan); h = if mag(f) > 0.3 then norm(f) else hr; if dot(h, hr) < -0.2 and mag(f) < 0.6 then h = hr end; hr = h
        else
            local s = self.s - x * L; local n = #b.P; local i = clamp(floor(s), 1, n - 1); local q = s - i
            grund = lerp(b.P[i], b.P[i + 1], q); q = clamp(q, 0, 1); tan = lerp(b.T[i], b.T[i + 1], q); kr = lerp(b.K[i], b.K[i + 1], q); h = b.H[i]
        end
        if j == 1 then self.kurs = h; hr = h end
        local seit = cross(h, UP); local oben = norm(cross(seit, tan))
        -- Schwung: in der Kurve will der Leib geradeaus weiter
        local zug_ = -kr * v2
        local we = lerp(A.fest[1], A.fest[2], sqrt(x)); local dk = 2 * lerp(A.daempf[1], A.daempf[2], x) * we; local tr = lerp(A.trag[1], A.trag[2], x)
        local boe = (seit * rau(self, zeit * 1.3 - x * 5, 1) + oben * rau(self, zeit * 1.6 - x * 6, 4)) * (1.6 + 3.0 * tempo) * self.boen * (0.3 + 0.7 * x)
        -- Gewicht: zwischen den Schulterblättern getragen, dahinter hängt er durch, umso mehr je langsamer
        local last = UP * (-9.81 * A.sack * (0.16 + 0.30 * sin(clamp(x * 1.25, 0, 1) * math.pi)) * (1.15 - 0.6 * math.min(tempo, 1)) * (1 - 0.5 * self.schlag))
        local f = zug_ * tr + boe + last - o[j] * (we * we) - ov[j] * dk
        ov[j] += f * dt; o[j] += ov[j] * dt
        -- Übergang zwischen Bahn und Haltung klingt weich ab
        if m[j] ~= ZERO then
            mv[j] += (m[j] * (-w * w) - mv[j] * (2 * w)) * dt; m[j] += mv[j] * dt
            if mag(m[j]) < 0.004 and mag(mv[j]) < 0.01 then m[j] = ZERO; mv[j] = ZERO end
        end
        local wh, wq
        if A.welle_fn then wh, wq = A.welle_fn(self, x, j) else
            local k = (self.kopfnr - floor(x * L / A.wellentempo * 60) - 1) % 360 + 1
            local gr = A.welle * (0.14 + 0.86 * smooth(x * 2.6)) * (1 + 0.35 * x)
            wh, wq = self.hoch[k] * gr, self.quer[k] * gr * A.seite
        end
        local ziel = grund + o[j] + m[j] + oben * wh + seit * wq
        if halt then ziel -= last / (we * we) end
        pts[j] = ziel
        -- Schräglage folgt der Kurve, vorn zuerst
        local quer = dot(kr, seit) * v2
        local rz = clamp(atan2(quer * 1.15, 9.81) * A.bank * self.bank, -1.35, 1.35) + self.rollen * (1 - x) - (wq * 0.10)
        local wr = lerp(A.roll[1], A.roll[2], x)
        rv[j] += ((rz - r[j]) * wr * wr - rv[j] * 1.15 * wr) * dt; r[j] += rv[j] * dt
        ups[j] = oben * cos(r[j]) + seit * sin(r[j])
    end
    -- ---- Hals: schaut voraus, bevor der Leib folgt
    local blick, rohr = self.blick, nil
    if type(blick) == "function" then blick = blick(self) elseif blick and type(blick) ~= "vector" then blick = if blick.alive then blick.pos + UP * 1.4 else nil end
    local tan = norm(pts[1] - pts[3]); local seit = norm(cross(tan, ups[1])); local oben = cross(seit, tan)
    if blick then rohr = norm(blick - pts[1])
    elseif not halt then rohr = norm(wert(b, "P", math.min(self.s + 9 + v * 0.35, #b.P + 20)) - pts[1]) end
    if rohr then
        local vorn = dot(rohr, tan); local gier, nick = atan2(dot(rohr, seit), math.max(vorn, -0.2)), math.asin(clamp(dot(rohr, oben), -1, 1))
        if vorn < -0.35 then gier *= 0.3; nick *= 0.3 end
        local grenze = if blick then 1.05 else 0.6
        self.kg = damp(self.kg, clamp(gier, -grenze, grenze), 3.2, dt); self.kn = damp(self.kn, clamp(nick, -0.8, 0.8), 3.2, dt)
    else self.kg = damp(self.kg, 0, 2, dt); self.kn = damp(self.kn, 0, 2, dt) end
    local hals = A.hals or 5
    for j = 1, hals do local k = (1 - (j - 1) / hals) ^ 2 * L / (N - 1) * hals * 0.34; pts[j] += (seit * self.kg + oben * self.kn) * k end
    -- ---- Geschwindigkeiten merken, für Treffer und für den nächsten Wechsel
    if self.p then for j = 1, N do self.pv[j] = (pts[j] - p[j]) / math.max(dt, 1e-3) end end
    self.p, self.hoehen = pts, ups
    e:body(pts, ups)
    local rest = 0.55; local grad = 180 / math.pi
    self.nicken = damp(self.nicken, self.nick_ziel, 5, dt)
    e:turn(A.kopf, -self.kg * rest * grad + rau(self, zeit * 0.7, 9) * 2.5, self.kn * rest * grad + self.nicken + rau(self, zeit * 0.9, 12) * 1.8 - self.maul_ist * 6, -self.kg * 10)
    -- ---- Maul: Atem, Brüllen
    local mz = math.max(self.maul, 0.05 + 0.05 * sin(zeit * 1.1))
    self.maul_ist = damp(self.maul_ist, mz, if mz > self.maul_ist then 9 else 4, dt)
    e:turn(A.kiefer, rau(self, zeit * 9, 3) * 2.2 * self.maul_ist, -A.maul * self.maul_ist + rau(self, zeit * 13, 5) * 2.0 * self.maul_ist, 0)
    if A.glieder then A.glieder(self, dt) else self:laufen(dt) end
    if A.nach then A.nach(self, dt) end
end

-- Beine: angelegt im schnellen Flug, rudernd im langsamen, beim Bremsen und Greifen nach vorn
function D:laufen(dt)
    local tempo = clamp((self.v - 14) / 26, 0, 1)
    for i, b in self.art.beine do
        local l = self.bein[i]
        local halt = math.max(if self.greifen then self.greifen else 0, self.bremst * 0.7)
        l.an = damp(l.an, tempo * (1 - halt), 2.2, dt); l.greif = damp(l.greif, halt, 4, dt)
        -- Der Ruderschlag kommt mit der Schubwelle an diesem Bein an
        local ph = self.phase - b[3] * self.art.laenge / self.art.wellentempo * 2 * math.pi * 0.4 + (if i % 2 == 0 then 1.1 else 0)
        local rud = sin(ph) * (1 - l.an) * (0.4 + self.schlag); local nach = sin(ph - 0.9) * (1 - l.an) * (0.4 + self.schlag); local spaet = sin(ph - 1.7) * (1 - l.an) * (0.4 + self.schlag)
        local zit = rau(self, self.uhr * 3.1, i * 3) * 3 * (0.4 + tempo)
        local g, s, n = l.greif, b[2], b[1]
        local e = self.e
        e:turn(n .. "_0", s * (-6 * l.an + 14 * g), 16 * l.an * -1 + rud * 22 + 20 * g + zit * 0.4, s * (18 * l.an - 10 * g))
        e:turn(n .. "_1", 0, -8 * l.an + nach * 20 + 22 * g + zit, 0)
        e:turn(n .. "_2", 0, -22 * l.an + spaet * 26 - 24 * g + zit * 1.5, 0)
    end
end

-- ---------------------------------------------------------------- Auskunft
-- Rachen (dort beginnt der Atem), Richtung des Kopfes, Kiefergelenk
function D:kopf()
    local a = self.e:bone(self.art.kopf); local c = self.e:bone(self.art.kiefer)
    local r = self:richtung(); local s = norm(cross(r, self.hoehen[1])); local g = self.art.schlund
    return a + r * g[1] + cross(s, r) * g[2], r, c
end
-- Blickrichtung des Kopfes in der Welt
function D:richtung()
    local p = self.p; local tan = norm(p[1] - p[3]); local seit = norm(cross(tan, self.hoehen[1])); local oben = cross(seit, tan)
    return norm(tan + seit * self.kg * 0.62 + oben * (self.kn * 0.62 + math.rad(self.nicken)))
end
-- Punkte des Leibs zwischen zwei Anteilen der Länge (0 = Hals, 1 = Schwanzspitze) als { ort, geschwindigkeit, radius }
function D:leib(a, z)
    local t, N = {}, self.art.punkte
    for j = math.max(1, math.floor(a * (N - 1)) + 1), math.min(N, math.ceil(z * (N - 1)) + 1) do
        local x = (j - 1) / (N - 1); t[#t + 1] = { self.p[j], self.pv[j], self.art.radius * (1 - 0.8 * smooth((x - 0.55) / 0.45)) }
    end
    return t
end
-- Trifft der Leib zwischen a und z eine stehende Kapsel (Fußpunkt, Höhe, Radius)? Gibt Ort und Geschwindigkeit des Treffers
function D:trifft(ziel, hoehe, radius, a, z)
    local q = self:leib(a or 0, z or 1)
    for i = 1, #q - 1 do
        for k = 0, 2 do
            local u = k / 3; local p, r = lerp(q[i][1], q[i + 1][1], u), lerp(q[i][3], q[i + 1][3], u)
            local y = clamp(p.y, ziel.y, ziel.y + hoehe)
            if mag(p - v3(ziel.x, y, ziel.z)) < r + radius then return p, lerp(q[i][2], q[i + 1][2], u) end
        end
    end
    return nil
end
-- Brüllen: Maul auf, Kopf hoch, Kopf und Hals beben. Kehrt sofort zurück.
function D:bruelle(dauer, o)
    o = o or {}; dauer = dauer or 2.4
    if self.ruf then stop(self.ruf) end
    self.ruf = go(function()
        self.nick_ziel = 6; wait(0.22)
        audio:play("drache_bruellen", { pos = self.p[1], vol = o.vol or 1, pitch = self.art.stimme * rand(0.94, 1.04), range = 260 })
        self.maul, self.nick_ziel = 1, if o.runter then -10 else 16
        local t = 0
        while t < dauer do
            local dt = time.dt; t += dt
            local nah = clamp(1 - mag(cam.pos - self.p[1]) / 110, 0, 1); M.beben(nah * 0.55 * (1 - t / dauer * 0.6))
            if M.wirkung > 0 and rand() < dt * 26 then local p, r = self:kopf(); fx:burst{ kind = "staub", pos = p, count = 1, vel = r * 14, spread = 2.2, size = 0.3, grow = 7, life = 0.8, drag = 2.4, color = { 0.8, 0.85, 0.9, 0.045 } } end
            wait(0)
        end
        self.maul, self.nick_ziel = 0, 0; self.ruf = nil
    end)
    return dauer + 0.22
end

-- ---------------------------------------------------------------- Wirkung auf die Welt
local beben, wind0, windet = 0, nil, 0
-- Kamera auf mindestens diesen Wert erschüttern
function M.beben(k) if k > beben then cam:shake(k - beben); beben = k end end
local function wirkung(d, dt)
    local A, p = d.art, d.p; local v, k = d.v, cam.pos
    -- Nächster Punkt des Leibs an der Kamera
    local nah, wo = 1e9, 1
    for j = 1, A.punkte, 3 do local l = mag(p[j] - k); if l < nah then nah = l; wo = j end end
    local kopf = mag(p[1] - k); local anflug = (d.kopf_alt or kopf) - kopf; d.kopf_alt = kopf
    d.nah = nah
    local wucht = clamp(v / 55, 0, 1.4) * A.radius ^ 0.5
    -- Vorbeiflug: der Ton beginnt kurz vor dem nächsten Punkt
    if d.stumm > 0 then d.stumm -= dt end
    if kopf < 75 and v > 22 and d.stumm <= 0 and anflug > 0 and kopf < 14 + v * 0.55 then
        d.stumm = 5; audio:play("drache_vorbei", { pos = p[1], vol = clamp(v / 60, 0.35, 1), pitch = A.stimme * lerp(0.82, 1.08, clamp(v / 75, 0, 1)), range = 170 })
    end
    -- Beben und Windstoß, solange der Leib vorbeizieht
    local druck = clamp(1 - (nah - 3) / 42, 0, 1); druck = druck * druck * wucht
    if druck > 0.02 then M.beben(druck * 0.85); windet = math.max(windet, druck * 5.5) end
    if M.wirkung <= 0 then return end
    local R = k and nah
    -- Laub und Halme, die der Sog um die Kamera hochreißt
    if druck > 0.06 and rand() < druck * dt * 70 * M.wirkung then
        local q = k + v3(rand(-7, 7), 0, rand(-7, 7)); q = v3(q.x, world:ground(q.x, q.z) + 0.15, q.z)
        local r = flat(norm(d.pv[wo] + v3(0, 0, 1e-4)))
        fx:burst{ kind = "brocken", pos = q, count = 2, area = v3(1.5, 0.1, 1.5), vel = r * (v * 0.16) + UP * rand(2, 5), spread = 2.4, size = rand(0.012, 0.03), life = 2.6, gravity = 2.2, drag = 0.9, wind = 1.5, color = { rand(0.10, 0.22), rand(0.13, 0.2), 0.05, 1 } }
    end
    if nah > 190 then return end
    -- Staub, Gischt und Furche unter dem Leib. Jedes Bild nur zwei Stellen prüfen
    for _ = 1, 2 do
        local j = floor(rand(1, A.punkte * 0.85)); local q = p[j]; local y = world:ground(q.x, q.z); local wa = world:water(q.x, q.z)
        local nass = wa and wa.y > y; if nass then y = wa.y end
        local hoehe = q.y - y; local reich = 9 + A.radius * 3
        if hoehe > reich or hoehe < -1 then continue end
        local s = clamp(1 - hoehe / reich, 0, 1) * wucht; local r = norm(d.pv[j] + v3(0, 0, 1e-4)); local seite = cross(r, UP) * (if rand() < 0.5 then -1 else 1); q = v3(q.x, y + 0.1, q.z)
        if nass then
            if rand() < s * dt * 150 * M.wirkung then world:ripple(q + seite * rand(0, 2.5), rand(0.6, 1.5) * (0.6 + s), rand(0.8, 2) * s) end
            if rand() < s * s * dt * 130 * M.wirkung then
                fx:burst{ kind = "staub", pos = q + seite * rand(0, 2), count = 3, area = v3(1, 0.1, 1), vel = r * v * 0.30 + seite * rand(2, 7) * s + UP * rand(3, 9) * s, spread = 2, size = 0.22, grow = 7, life = 1.3, gravity = 5, drag = 1.3, color = { 0.82, 0.9, 0.95, 0.20 } }
                fx:burst{ kind = "brocken", pos = q + seite * rand(0, 2), count = 4, area = v3(0.8, 0, 0.8), vel = r * v * 0.25 + seite * rand(1, 6) + UP * rand(4, 9) * s, spread = 2, size = 0.02, life = 1.2, gravity = 9.8, drag = 0.3, color = { 0.8, 0.9, 0.95, 0.8 } }
            end
        elseif rand() < s * dt * 90 * M.wirkung then
            fx:burst{ kind = "staub", pos = q + seite * rand(0, 3), count = 3, area = v3(1.6, 0.1, 1.6), vel = r * v * 0.16 + seite * rand(2, 6) * s + UP * rand(0.5, 2), spread = 1.2, size = 0.5, grow = 6, life = 2.4, drag = 1.4, wind = 0.6, color = { 0.42, 0.36, 0.28, 0.11 } }
            fx:burst{ kind = "brocken", pos = q, count = 2, area = v3(1.6, 0, 1.6), vel = r * v * 0.2 + seite * rand(1, 5) + UP * rand(2, 6) * s, spread = 1.5, size = rand(0.015, 0.04), life = 2, gravity = 5, drag = 0.7, color = { 0.13, 0.12, 0.06, 1 } }
        end
    end
    -- Dunst reißt an Schultern und Kamm ab, vor allem unter Kraft und in der Höhe
    local neblig = clamp((p[1].y - 26) / 40, 0, 1) * 0.7 + 0.3 * clamp((v - 38) / 25, 0, 1)
    if nah < 170 and rand() < neblig * dt * 34 * M.wirkung * clamp(v / 30, 0, 1.5) then
        local j = floor(rand(2, A.punkte * 0.9)); local q = p[j] + d.hoehen[j] * A.radius * rand(0.3, 1)
        fx:burst{ kind = "staub", pos = q, count = 1, vel = d.pv[j] * 0.35, spread = 1.2, size = 0.6, grow = 8, life = 2.2, drag = 1.6, wind = 1, color = { 0.92, 0.95, 1, 0.055 } }
    end
end

-- ---------------------------------------------------------------- Verwaltung
function M.neu(e, o)
    o = o or {}
    local A = o.art or M.SCHLANGE; local N = A.punkte
    local d = setmetatable({ e = e, art = A, v = o.v or 40, v0 = o.v or 40, s = 0, t = 0, uhr = 0, saat = o.saat or rand(0, 60), phase = rand(0, 6.28), kraft = 0.4, schlag = 0.5, stoss = 0, puffer = 0, kopfnr = 1, hoch = table.create(360, 0), quer = table.create(360, 0),
        o = table.create(N, ZERO), ov = table.create(N, ZERO), m = table.create(N, ZERO), mv = table.create(N, ZERO), pv = table.create(N, ZERO), r = table.create(N, 0), rv = table.create(N, 0), weich = 2.2, modus = "bahn", kurs = v3(0, 0, -1),
        eile = 1, boen = 1, bank = 1, rollen = 0, schwebe = 0.45, bremst = 0, kg = 0, kn = 0, maul = 0, maul_ist = 0, nicken = 0, nick_ziel = 0, stumm = 0, bein = {}, still = o.still }, D)
    for i = 1, 360 do local q = d.phase - (361 - i) / 60 * math.pi * 2 * 0.42; d.hoch[i] = sin(q + 0.45 * sin(q)) * d.schlag; d.quer[i] = sin(q * 0.5 + 0.8) * (0.35 + 0.65 * d.schlag) end; d.kopfnr = 360
    for i in A.beine or {} do d.bein[i] = { an = 1, greif = 0 } end
    e.solid = false
    if A.anfang then A.anfang(d, o) end
    table.insert(M.liste, d)
    return d
end
function M.weg(d) if d.ruf then stop(d.ruf) end for i, x in M.liste do if x == d then table.remove(M.liste, i); break end end if d.e.alive then d.e:remove() end end
function M.update(dt)
    if dt <= 0 then return end
    local teil = math.min(dt, 0.05)
    for i = #M.liste, 1, -1 do
        local d = M.liste[i]
        if not d.e.alive then table.remove(M.liste, i); continue end
        d:schritt(teil)
        if not d.still then wirkung(d, teil) end
    end
    beben = math.max(beben - time.real_dt * 1.9, 0)
    -- Der Windstoß biegt die Pflanzen und legt sich wieder
    if windet > 0.01 or wind0 then
        wind0 = wind0 or world.env.wind
        M.boe = damp(M.boe or 0, windet, if windet > (M.boe or 0) then 7 else 1.3, dt); windet = math.max(windet - dt * 6, 0)
        if M.boe < 0.02 and windet <= 0.01 then world.env.wind = wind0; wind0 = nil; M.boe = 0 else world.env.wind = wind0 + M.boe end
    end
end
M.Drache = D
return M
