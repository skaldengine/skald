-- Der Lindwurm: Flugmodell aus drachenflug.luau, dazu Flügel, die arbeiten. Der Abschlag hebt den Leib, der Aufschlag faltet das Handgelenk,
-- die Haut bläht sich unter Last und flattert auf dem Weg nach oben. Wie oft und wie tief er schlägt, folgt aus Tempo, Steigung und Gewicht.
--   local wurm = require("lindwurm")
--   local d = wurm.neu(wesen, { v = 26 }); d:fliege({ … }); wurm.lande(d, ort, richtung); wurm.starte(d, { … })     flug.update(dt) treibt ihn an
-- Felder: d.schlagen (nil = von selbst, 0 = gleiten, 1 = voll), d.stuerzen 0…1 (Flügel halb zu), d.auf 0…1 (aufgerichtet), d.falten 0…1 (Flügel am Leib)
local flug = require("drachenflug")
local M = {}
local mag, norm, cross, dot = vector.magnitude, vector.normalize, vector.cross, vector.dot
local sin, cos, floor, exp, pi, tau = math.sin, math.cos, math.floor, math.exp, math.pi, math.pi * 2
local grad = 180 / math.pi

-- Richtung jeder Bahn der Flughaut vom Handgelenk nach außen (x, z), rechte Seite. Die vierte hängt am Unterarm.
local TUCH = { { 0.80, 0.60 }, { 0.52, 0.85 }, { 0.10, 0.99 }, { -0.06, 1.0 } }
local FINGER = { { 1.0, 0.05 }, { 0.80, 0.60 }, { 0.33, 0.94 }, { -0.12, 0.99 } }
-- Wie weit sich jeder Finger beim Falten an den Unterarm legt
local ZU = { 100, 66, 34, 6 }
local SEITEN = { { "l", -1 }, { "r", 1 } }
local NAMEN = {}
for i, s in SEITEN do
    local n = { f = {}, t = {} }; NAMEN[i] = n
    for k = 0, 3 do n.f[k + 1] = { `f{k}_{s[1]}_0`, `f{k}_{s[1]}_1`, `f{k}_{s[1]}_2` }; n.t[k + 1] = { `tuch{k}_{s[1]}_0`, `tuch{k}_{s[1]}_1` } end
    for _, w in { "fl_%s_0", "fl_%s_1", "fl_%s_2", "daumen_%s", "vorn_%s", "bein_%s_0", "bein_%s_1", "bein_%s_2", "zeh_%s_0", "zeh_%s_1" } do n[(string.gsub(w, "_%%s", ""))] = string.format(w, s[1]) end
end

local function rau(d, t, k) t += d.saat; return sin(t + k) * 0.5 + sin(t * 2.31 + k * 2.7) * 0.3 + sin(t * 4.7 + k * 1.3) * 0.2 end
-- Lage im Schlag: 0 oben, AB unten, 1 wieder oben. Der Abschlag dauert länger, weil er gegen das Gewicht arbeitet
local AB = 0.56
local function lage(t) t = t % 1; return if t < AB then cos(pi * t / AB) else -cos(pi * (t - AB) / (1 - AB)) end
local function huegel(t, a, b) t = t % 1; if t < a then t += 1 end; local x = (t - a) / (b - a); return if x > 0 and x < 1 then sin(pi * x) ^ 2 else 0 end

local function vor(d, dt)
    -- Langsamer Flug und Steigen brauchen Schläge, im schnellen Flug trägt der Fahrtwind
    local halt = d.modus == "halt"
    local not_ = if halt then 0 else clamp((19 - d.v) / 9, 0, 1)
    -- Wer steigt, schlägt: gleitend gewinnen zehn Tonnen keine Höhe
    local steigt = if halt or not d.kurs then 0 else clamp(d.kurs.y * 7, 0, 0.95)
    local will = d.schlagen or math.max(d.kraft * 1.25, not_, d.bremst * 0.9, d.auf * 0.9, steigt)
    if not d.schlagen and not halt and will < 0.62 then
        -- Zwei, drei Schläge, dann gleiten
        d.gleit -= dt
        if d.gleit <= 0 then d.gleitet = not d.gleitet; d.gleit = if d.gleitet then rand(1.3, 2.8) else rand(2.2, 3.4); if not d.gleitet then d.takt = math.floor(d.takt) + AB end end
        will = if d.gleitet then 0 else math.max(will, 0.45)
    elseif d.gleitet then d.gleitet = false; d.gleit = rand(2, 3.4); d.takt = floor(d.takt) + AB end
    if halt and not d.schlagen then will = 0 end
    if d.stuerzen > 0.3 then will = 0 end
    d.will = damp(d.will, will, if will > d.will then 5 else 2.4, dt)
    local vorher = d.takt
    d.takt += lerp(0.66, 0.92, d.will) * dt
    d.phase = (d.takt - AB / 2) * tau + pi / 2 - 0.9
    -- Beginn des Abschlags: Ton, Druckwelle auf dem Boden
    if d.will > 0.2 and floor(vorher - 0.06) ~= floor(d.takt - 0.06) and not d.still then
        local p = d.p and d.p[9]
        if p then
            local l = mag(p - cam.pos)
            if l < 220 then audio:play("drache_fluegel", { pos = p, vol = 0.35 + 0.65 * d.will, pitch = rand(0.92, 1.05), range = 190 }) end
            if l < 40 then flug.beben(0.30 * d.will * (1 - l / 40)) end
            d.druck = d.will
        end
    end
    if halt then d.auf = damp(d.auf, 0, 2.6, dt) elseif not d.fest_auf then d.auf = damp(d.auf, clamp((14 - d.v) / 7, 0, 1) * 0.8 + d.bremst * 0.35, 1.6, dt) end
end

-- Der Leib steigt mit dem Abschlag und sackt im Aufschlag, der Kopf bleibt ruhiger, der Schwanz kommt später
local function welle(d, x)
    local t = d.takt - math.max(x - 0.3, 0) * 0.42
    local a = 0.62 * d.will * (0.22 + 0.78 * smooth(x * 3.4)) * (1 + 0.5 * smooth((x - 0.45) * 2))
    local wh = -sin((t - 0.03) * tau) * a
    -- Aufgerichtet: vorn hoch, hinten tief, um die Schultern gedreht
    if d.auf > 0.01 then wh += d.auf * (if x < 0.30 then (0.30 - x) * 9.5 else -(x - 0.30) * 10 * (1 - 0.35 * x)) end
    return wh + 0.10 * rau(d, d.uhr * 0.8 - x * 2, 5) * x, (0.16 * sin(d.uhr * 0.9 - x * 3.2 + d.saat) + 0.12 * rau(d, d.uhr * 0.7 - x * 2.4, 8)) * x * x * (2.2 + d.will)
end

local function fluegel(d, dt)
    local e, w = d.e, d.will
    d.zu = damp(d.zu, d.falten, if d.falten > d.zu then 2.2 else 4.5, dt); d.sturz = damp(d.sturz, d.stuerzen, 2.6, dt)
    local zu, st, auf = d.zu, d.sturz, d.auf * (1 - d.zu)
    local offen = 1 - zu
    local tempo = clamp(d.v / 40, 0, 1.4)
    -- Rollen: der hohe Flügel arbeitet, der tiefe gibt nach
    local quer = clamp(d.rv[8] * 0.35, -0.5, 0.5)
    local zeit = d.uhr
    for i, sx in SEITEN do
        local s, n = sx[2], NAMEN[i]
        local t = d.takt - (if s < 0 then 0.012 else 0)
        local L, L2, L3 = lage(t), lage(t - 0.07), lage(t - 0.13)
        -- Schlagwinkel: oben 46°, unten -30°, gleitend leicht hochgestellt
        local gleit = 7 + 2.2 * rau(d, zeit * 0.9, i * 5) + (1 - w) * (6.5 * rau(d, zeit * 0.55, 3) + s * 5 * rau(d, zeit * 1.3, 11)) - quer * s * 26 - 5 * tempo * (1 - w)
        local amp = (34 + 10 * w) * w * offen
        local hebt = huegel(t, AB - 0.05, 1.03) * w * offen
        local last = (huegel(t, -0.02, AB + 0.02) * 1.25 - hebt * 0.55) * w + (1 - w) * (0.42 + 0.15 * rau(d, zeit * 1.7, i))
        local a = gleit * offen + 6 * w + L * amp + auf * 10
        local fegen = (L * 7 * w + 5 * hebt + (1 - w) * 7 * rau(d, zeit * 0.5, 6)) * offen - auf * 14 + st * 34
        local kipp = (-13 * sin(pi * clamp((t % 1) / AB, 0, 1)) * (if (t % 1) < AB then 1 else 0) + 24 * hebt) * w + auf * 16 + (3 + 4 * (1 - w)) * rau(d, zeit * 1.1, i * 3)
        -- Falten: Oberarm zurück, Unterarm vor, Hand zurück. Beim Aufschlag nur halb
        local f = math.max(zu, hebt * 0.50, st * 0.58)
        e:turn(n.fl_0, -s * (fegen + 34 * f + 8 * zu), kipp * (1 - f * 0.6) - 8 * zu, s * (a + 30 * zu - 6 * st))
        e:turn(n.fl_1, s * 74 * f, 4 * hebt, s * ((-6 - 8 * w) * hebt - 26 * zu + (L2 - L) * 9 * w + last * 3))
        -- Das Handgelenk hängt nach: hoch unter Last, schlaff nach unten beim Heben
        local hand = (last * 7 - hebt * 34 + (L3 - L) * 12 * w) * offen - 6 * zu - 5 * st
        e:turn(n.fl_2, -s * (88 * f), kipp * 0.25 * offen + 5 * hebt, s * hand)
        e:turn(n.daumen, s * (12 + 14 * zu), 10 * f + 6 * sin(zeit + i), 0)
        for k = 1, 4 do
            local r, q = FINGER[k], n.f[k]
            local y = -ZU[k] * f * (0.55 + 0.45 * zu) * (if k == 1 then 0.9 else 1) + (if k == 1 then 5 * auf else -4 * auf * (k - 2.5))
            local flatter = rau(d, zeit * (9 + k) + k * 2, k) * (1.2 + 3.2 * hebt + 1.4 * tempo * (1 - f))
            local b1 = last * 8 - hebt * 12 + flatter * 0.35 - 3; local b2 = last * 13 - hebt * 15 + flatter - 4
            b1 *= offen; b2 *= offen
            e:turn(q[1], s * y, -r[2] * b1 * 0.5, s * r[1] * b1 * 0.5)
            e:turn(q[2], s * -9 * f, -r[2] * b1, s * r[1] * b1)
            if d.fern then continue end
            e:turn(q[3], s * -9 * f, -r[2] * b2, s * r[1] * b2)
            -- Haut zwischen den Fingern: Bauch unter Last, beim Heben schlägt sie um und knattert
            local g = TUCH[k]; local kn = rau(d, zeit * (13 + 2 * k), k * 4 + i) * (2 + 9 * hebt + 4 * tempo) * offen
            local bau = (last * 13 - hebt * 16 + kn * 0.5) * (1 - 0.6 * f) - 8 * zu
            e:turn(n.t[k][1], s * y * 0.55, -g[2] * bau, s * g[1] * bau)
            local ge = -bau * 1.75 + kn; e:turn(n.t[k][2], 0, -g[2] * ge, s * g[1] * ge)
        end
        e:turn(n.vorn, 0, 10 * last - 6 * hebt, 0)
        -- Druck unter dem Flügel: Staub und Laub, wenn der Boden nah ist
        if d.druck > 0.05 and flug.wirkung > 0 and not d.still then
            local h = e:bone(n.fl_2); local y = world:ground(h.x, h.z); local wa = world:water(h.x, h.z); local nass = wa and wa.y > y; if nass then y = wa.y end
            local nah = clamp(1 - (h.y - y) / 13, 0, 1) * d.druck
            if d.boden and h.y - d.boden < 9 then y = d.boden; nah = clamp(1 - (h.y - y) / 11, 0, 1) * d.druck; nass = false end
            if nah > 0.05 then
                local m = v3(h.x, y + 0.2, h.z); local farbe = if nass then { 0.85, 0.92, 0.96, 0.16 } else { 0.42, 0.37, 0.30, 0.13 }
                for _ = 1, 5 do local r = norm(v3(rand(-1, 1), 0.02, rand(-1, 1))); fx:burst{ kind = "staub", pos = m + r * 1.6, count = 2, vel = r * rand(6, 12) * (0.5 + nah), spread = 1.2, size = 0.5, grow = 6, life = 1.7, drag = 2.2, wind = 0.5, color = farbe } end
                if nass then world:ripple(m, 2.4, 2.2 * nah) else fx:burst{ kind = "brocken", pos = m, count = floor(8 * nah), area = v3(3, 0, 3), vel = UP * 3, spread = 5, size = rand(0.012, 0.03), life = 2.2, gravity = 3.5, drag = 1.1, wind = 1.2, color = { 0.16, 0.13, 0.05, 1 } } end
            end
            if i == 2 then d.druck = 0 end
        end
    end
    -- Fahnen feuchter Luft an den Spitzen, wenn er schnell zieht
    if not d.still and flug.wirkung > 0 and d.v > 34 and d.nah and d.nah < 140 and rand() < dt * 40 * flug.wirkung then
        local p = e:bone(NAMEN[if rand() < 0.5 then 1 else 2].f[1][3]); fx:burst{ kind = "staub", pos = p, count = 1, vel = d.pv[8] * 0.12, spread = 0.2, size = 0.10, grow = 5, life = 0.9, drag = 1, color = { 0.93, 0.96, 1, 0.09 } }
    end
end

-- Beine: im Flug nach hinten gestreckt, zum Greifen nach vorn, stehend mit den Füßen auf dem Fels
local function beine(d, dt)
    local e = d.e; local greif = math.max(d.greifen or 0, if d.modus == "bahn" then smooth((d.auf - 0.25) * 1.6) * 0.45 else 0)
    d.gr = damp(d.gr, greif, 3.2, dt); d.steht = damp(d.steht, if d.fuss then 1 else 0, if d.fuss then 7 else 5, dt)
    local g, st = d.gr, d.steht; d.stand = d.fuss or d.stand
    for i, sx in SEITEN do
        local s, n = sx[2], NAMEN[i]
        local z = rau(d, d.uhr * 1.9, i * 4) * 3 * (1 - st); local wip = sin((d.takt - 0.2) * tau) * 5 * d.will * (1 - st)
        local h, k, f = lerp(-88, 34, g) + z + wip, lerp(24, -4, g) + z, lerp(-32, 26, g) + z * 2
        if st > 0.01 and d.p and d.stand then
            -- Zwei Glieder auf den Fuß ausrichten: Hüfte und Knie in der Ebene des Leibs, der Mittelfuß bleibt steil
            local L = d.art.laenge / (d.art.punkte - 1); local q = 7.55 / L + 1; local j = floor(q); local pa = lerp(d.p[j], d.p[j + 1], q - j)
            local r = norm(d.p[j - 1] - d.p[j + 2]); local o = norm(d.hoehen[j] - r * dot(d.hoehen[j], r))
            local ziel = d.stand[i] + v3(0, 0.62, 0) - d.richt * 0.30
            local w = ziel - (pa - o * 0.18); local vx, vy = dot(w, r), dot(w, o)
            local l1, l2 = 1.40, 1.48; local l = clamp(mag(v3(vx, vy, 0)), 0.5, l1 + l2 - 0.02)
            -- Winkel gegen "gerade nach unten", vorwärts positiv
            local zum = math.atan2(vx, -vy); local c1 = math.acos(clamp((l1 * l1 + l * l - l2 * l2) / (2 * l1 * l), -1, 1)); local a1 = zum + c1; local knie = v3(math.sin(a1) * l1, -math.cos(a1) * l1, 0)
            local a2 = math.atan2(vx - knie.x, -(vy - knie.y))
            -- Ruhelage: Oberschenkel 40° nach vorn, Unterschenkel 62° nach hinten, Mittelfuß 40° nach vorn
            local neig = math.atan2(r.y, mag(flat(r))) * grad
            local H = a1 * grad - 40; local K = (a2 - a1) * grad + 40 + 62; local F = (8 - neig) - 40 - (H + K)
            h, k, f = lerp(h, H, st), lerp(k, K, st), lerp(f, F, st)
            d.zehen = -(h + k + f) - neig
        end
        e:turn(n.bein_0, s * (-5 + 6 * g) * (1 - st), h, s * (8 - 14 * g) * (1 - st)); e:turn(n.bein_1, 0, k, 0); e:turn(n.bein_2, 0, f, 0)
        local z0 = lerp(lerp(-38, 30, g), d.zehen or 0, st); e:turn(n.zeh_0, 0, z0, 0); e:turn(n.zeh_1, 0, lerp(lerp(30, -34, g), d.zehen or 0, st), 0)
    end
end

M.ART = {
    laenge = 15.6, punkte = 27, kopf = "head", kiefer = "jaw", maul = 36, kopflang = 2.2, schlund = { 1.4, -0.22 }, radius = 1.15,
    schub = 10, takt = { 0, 0 }, welle = 0, wellentempo = 11, seite = 0, fest = { 8.5, 3.2 }, daempf = { 0.75, 0.42 }, trag = { 0.06, 0.34 }, sack = 0.35, roll = { 3.4, 2.4 }, bank = 1.0, hals = 7, stimme = 0.86,
    vor = vor, welle_fn = welle, glieder = function(d, dt) fluegel(d, dt); beine(d, dt) end,
    anfang = function(d, o) d.takt = o.takt or rand(0, 1); d.will = 0.5; d.gleit = rand(1, 3); d.gleitet = false; d.auf = 0; d.falten = 0; d.zu = 0; d.stuerzen = 0; d.sturz = 0; d.druck = 0; d.gr = 0; d.steht = 0 end,
}
function M.neu(e, o) o = table.clone(o or {}); o.art = M.ART; return flug.neu(e, o) end

-- ---------------------------------------------------------------- Landen, sitzen, abheben
-- Haltung auf dem Fels. ort = Mitte zwischen den Füßen, richtung = waagerechte Blickrichtung. d.ducken 0…1, d.recken 0…1
function M.sitz(ort, richtung)
    local f = norm(flat(richtung))
    return function(d, t)
        d.duck = damp(d.duck or 0, d.ducken or 0, 6, time.dt); d.reck = damp(d.reck or 0, d.recken or 0, 3.5, time.dt)
        local du, re = d.duck, d.reck; local at = sin(t * 1.5) * 0.05 + 0.02 * sin(t * 0.7)
        local h = ort + UP * (2.28 - 0.62 * du) - f * (0.15 + 0.35 * du); local s = h + f * lerp(lerp(2.55, 2.0, re), 2.95, du) + UP * (lerp(lerp(1.75, 2.35, re), 0.75, du) + at)
        local n = s + f * lerp(lerp(0.75, 1.0, re), 1.9, du) + UP * (lerp(lerp(1.75, 2.15, re), 0.75, du) + at * 1.5); local k = n + f * lerp(1.95, 1.8, du) + UP * (lerp(lerp(0.15, 0.55, re), 0.35, du) + at * 2)
        local q = cross(f, UP); local wedel = sin(t * 0.6) * 0.8
        return flug.haltung({ k, n, s, h, h - f * 2.3 - UP * 0.35, h - f * 4.5 - UP * 1.15 + q * wedel * 0.3, h - f * 6.0 - UP * 2.9 + q * wedel, h - f * 6.9 - UP * 5.0 + q * wedel * 1.6 }, d.art.laenge, d.art.punkte)
    end
end
-- Landen. Kehrt zurück, wenn er sitzt (innerhalb von go oder einer Szene rufen). fuesse = eigene Fußpunkte { links, rechts }
function M.lande(d, ort, richtung, o)
    o = o or {}
    local f = norm(flat(richtung)); local q = cross(f, UP); d.richt = f; d.boden = ort.y
    -- Anflug tief von unten: das letzte Steigen frisst die Fahrt
    local von = ort - f * 78 + UP * (o.hoch or 24) - q * (o.seit or 14)
    local da = false
    d:fliege({ { von, 24 }, { ort - f * 34 + UP * 8.5 - q * 3, 21 }, { ort - f * 13 + UP * 6.4, 13 }, { ort - f * 1.0 + UP * 5.6, 7.5, ruf = function() da = true end }, ort + f * 6 + UP * 9 }, { neu = o.neu, v = o.neu and 26 or nil })
    d.stuerzen = 0
    while not da do if d.modus ~= "bahn" then return end if d.p and mag(d.p[1] - ort) < 24 then d.greifen = 1; d.schlagen = 1 end wait(0) end
    d.schlagen, d.fest_auf = 1, true
    d:halte(M.sitz(ort, f), { weich = 3.2 })
    d.fuss = o.fuesse or { ort - q * 0.98, ort + q * 0.98 }
    d.blick = d.blick or o.blick or ort + f * 26 - UP * 7
    wait(0.42)
    -- Aufsetzen: zehn Tonnen
    d.greifen = 0; d.ducken = 0.75
    if not d.still then
        local nah = clamp(1 - mag(cam.pos - ort) / 90, 0, 1); flug.beben(0.25 + 0.7 * nah); audio:play("boden", { pos = ort, vol = 1, pitch = 0.6, range = 120 })
        for _, p in d.fuss do
            fx:burst{ kind = "staub", pos = p + UP * 0.2, count = 16, area = v3(0.8, 0.1, 0.8), vel = UP * 1.2, spread = 4.5, size = 0.4, grow = 6, life = 2, drag = 2, color = { 0.5, 0.46, 0.4, 0.2 } }
            fx:burst{ kind = "brocken", pos = p, count = 26, area = v3(0.6, 0.1, 0.6), vel = UP * 2.5, spread = 4, size = rand(0.02, 0.06), life = 2.4, gravity = 9.8, color = { 0.30, 0.28, 0.25, 1 } }
        end
    end
    wait(0.28); d.ducken = 0; d.schlagen = 0.7; wait(0.9); d.schlagen = 0.35; wait(0.6); d.schlagen = 0; d.fest_auf = false; d.auf = 0; wait(0.25); d.falten = o.falten or 0.86
    wait(1.0); d.schlagen = nil
end
-- Abheben: ducken, Flügel hoch, Absprung in den ersten Abschlag. Kehrt nach dem Absprung zurück
function M.starte(d, wege, o)
    o = o or {}
    d.ducken, d.auf, d.schlagen = 1, 0, 0; wait(0.42)
    -- Ein voller Aufschlag aus der Hocke, der Absprung fällt mit dem Beginn des Abschlags zusammen
    local n = floor(d.takt) + 1; d.takt = n - 1 + 0.62; d.falten = 0; d.schlagen = 1; d.will = 0.85
    while d.takt < n - 0.10 do wait(0) end
    d.ducken = 0; d.recken = 1; wait(0.10)
    local ort = d.fuss and (d.fuss[1] + d.fuss[2]) / 2 or d.p[12]
    d.fuss = nil; d.recken = 0; d.greifen = 0.2; d.v = o.v or 9
    d:fliege(wege); d.v0 = o.v0 or 22
    if not d.still then
        flug.beben(0.6 * clamp(1 - mag(cam.pos - ort) / 80, 0, 1))
        fx:burst{ kind = "brocken", pos = ort, count = 60, area = v3(1.6, 0.1, 1.6), vel = UP * 3 - d.richt * 3, spread = 4, size = rand(0.02, 0.05), life = 2.6, gravity = 9.8, color = { 0.3, 0.28, 0.25, 1 } }
    end
    go(function() wait(1.4); d.greifen = 0; wait(1.6); if d.modus == "bahn" then d.schlagen = nil; d.boden = nil end end)
end
return M
