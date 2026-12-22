-- Leben am Himmel: Drachen, die in der Ferne um die Gipfel ziehen, Vogelschwärme, Reiher, Segler an den Klippen, Laub und Pollen im Licht.
-- Dazu die Regie: große Auftritte (himmel.regie) und die Stücke der zweiten Stufe des Endkampfs (einbruch, kreise, atem, fegen, hinaus).
--   local himmel = require("himmel")
--   function start() himmel.start{ gipfel = { { v3(-120, 60, -260), 70 } }, voegel = 90 } end
--   function tick(dt) himmel.tick(dt) end            -- treibt auch drachenflug an, flug.update nicht noch einmal rufen
--   himmel.regie{ was = "vorbei", ort = held.pos, richtung = v3(0, 0, -1) }
local flug, wurm = require("drachenflug"), require("lindwurm")
local M = { dichte = 1, laub = 0, schwaerme = {}, reiher = {}, segler = {}, ferne = {} }
local mag, norm, cross, dot = vector.magnitude, vector.normalize, vector.cross, vector.dot
local sin, cos, floor, atan2 = math.sin, math.cos, math.floor, math.atan2
local grad, tau = 180 / math.pi, math.pi * 2

-- ---------------------------------------------------------------- Vögel
local POSE = { vogel = { "vogel0", "vogel1", "vogel2", "vogel3" }, segler = { "segler0", "segler1", "segler2" } }
-- Reihenfolge der Stellungen in einem Flügelschlag, dahinter die zum Gleiten
local SCHLAG = { vogel = { 1, 2, 3, 4, 4, 3, 2 }, segler = { 1, 2, 3, 2 } }
local GLEIT = { vogel = 3, segler = 2 }
local function vogel(art, p, v, farbe, groesse)
    local b = { art = art, p = p, v = v, e = {}, i = 1, ph = rand(0, 1), takt = if art == "segler" then rand(8, 10) else rand(3.6, 4.8), gl = rand(0.4, 2), schl = true, g = groesse }
    local t = rand(0.75, 1.25)
    for k, m in POSE[art] do b.e[k] = world:spawn{ model = m, pos = p, scale = groesse, rt = false, wind = false, visible = k == 1, tint = { farbe[1] * t, farbe[2] * t, farbe[3] * t, 1 }, tags = { "himmel" } } end
    return b
end
local function weg(b) for _, e in b.e do if e.alive then e:remove() end end end
-- Stellung, Ort und Lage setzen. eile = wie sehr er schlägt
local function zeige(b, dt, a, eile)
    local S = SCHLAG[b.art]
    b.gl -= dt
    if b.gl <= 0 then b.schl = not b.schl; b.gl = if b.schl then rand(0.7, 2.2) elseif b.art == "segler" then rand(0.6, 2.4) else rand(0.35, 1.3) end
    local i
    if b.schl or eile > 0.35 or b.v.y > 2.4 then b.ph += dt * b.takt * (1 + 0.5 * eile); i = S[floor(b.ph * #S) % #S + 1] else i = GLEIT[b.art] end
    if i ~= b.i then b.e[b.i].visible = false; b.i = i; b.e[i].visible = true end
    local e, v = b.e[i], b.v; e.pos = b.p
    local h = math.sqrt(v.x * v.x + v.z * v.z) + 1e-3; local quer = (a.x * v.z - a.z * v.x) / h
    b.r = damp(b.r or 0, clamp(quer * 5, -68, 68), 5, dt)
    e:rotate(atan2(-v.x, -v.z) * grad, atan2(v.y, h) * grad * 0.8, b.r)
end

-- Schwarm: jeder Vogel hat einen Platz in einer Wolke, die sich beim Fliegen dreht und verformt. Drachen in der Nähe treiben ihn auseinander.
-- o = { mitte, radius, zahl, art, farbe, groesse, tempo, weite, tief }
function M.schwarm(o)
    local s = { mitte = o.mitte, radius = o.radius or 60, tempo = o.tempo or 13, weite = o.weite or 9, tief = o.tief or 0, w = rand(0, tau), t = rand(0, 90), b = {}, dreh = if rand() < 0.5 then -1 else 1, angst = 0, laut = 0 }
    local c = o.von or (s.mitte + v3(cos(s.w), 0, sin(s.w)) * s.radius); s.c = c; s.cv = v3(0, 0, 0)
    for i = 1, floor((o.zahl or 80) * M.dichte + 0.5) do
        local r = norm(v3(rand(-1, 1), rand(-1, 1), rand(-1, 1)) + v3(1e-3, 0, 0)) * rand() ^ 0.45; r = v3(r.x * 1.5, r.y * 0.55, r.z)
        local b = vogel(o.art or "vogel", c + r * s.weite, v3(rand(-3, 3), 0, rand(-3, 3)), o.farbe or { 0.022, 0.021, 0.024 }, (o.groesse or 0.8) * rand(0.88, 1.12)); b.o = r; b.k = rand(0, 20); s.b[i] = b
    end
    table.insert(M.schwaerme, s); return s
end
local schreck = {}
-- Alles, wovor Vögel fliehen: { ort, reichweite }. M.scheuche(ort, reichweite) erschreckt einmalig
local function gefahren()
    table.clear(schreck)
    for _, d in flug.liste do if d.p then local n = #d.p; local r = 26 + d.v * 0.35; schreck[#schreck + 1] = { d.p[1], r }; schreck[#schreck + 1] = { d.p[floor(n * 0.45)], r * 0.8 } end end
    if M.knall then schreck[#schreck + 1] = M.knall end
end
local function schwarm_tick(s, dt)
    s.t += dt; local t = s.t
    -- Die Mitte kreist, zieht mal weiter, mal enger, und kippt in der Höhe
    s.w += s.dreh * s.tempo / s.radius * dt * (1 + 0.25 * sin(t * 0.31))
    local R = s.radius * (0.8 + 0.3 * sin(t * 0.17)); local z = s.mitte + v3(cos(s.w) * R, sin(t * 0.23) * 7 + sin(t * 0.61) * 3, sin(s.w) * R)
    local v0 = (z - s.c) * 0.8; s.c += v0 * dt; s.cv = v0
    local a1, a2 = t * 0.55, sin(t * 0.8) * 0.8; local c1, s1, c2, s2 = cos(a1), sin(a1), cos(a2), sin(a2)
    local puls = 0.75 + 0.35 * sin(t * 0.47) + 0.2 * sin(t * 1.3); local W = s.weite * puls
    local c, cv, angst, tief = s.c, s.cv, 0, s.tief
    local nah = {}; for _, g in schreck do if mag(g[1] - c) < g[2] + s.weite * 2.5 then nah[#nah + 1] = g end end
    -- Je Bild lenkt nur die Hälfte neu, alle fliegen weiter
    s.halb = not s.halb
    for i, b in s.b do
        if (i % 2 == 0) == s.halb and b.a then b.v += b.a * dt; b.p += b.v * dt; zeige(b, dt, b.a, b.e0); continue end
        local o, p, v = b.o, b.p, b.v; local w = sin(t * 1.7 + o.x * 3.1 + b.k * 0.05) * 0.35
        local x, y = o.x * c2 - (o.y + w) * s2, o.x * s2 + (o.y + w) * c2
        local q = c + v3(x * c1 - o.z * s1, y, x * s1 + o.z * c1) * W
        local a = (q - p) * 1.5 + (cv - v) * 1.4 + v3(sin(t * 2.1 + b.k), sin(t * 2.7 + b.k * 1.7) * 0.6, cos(t * 1.9 + b.k * 1.3)) * 3.5
        local e = 0
        for _, g in nah do local r = p - g[1]; local l = mag(r); if l < g[2] then local k = 1 - l / g[2]; a += r / (l + 0.1) * (k * 85) + UP * (k * 14); e = math.max(e, k) end end
        if p.y < tief then a += UP * ((tief - p.y) * 6) end
        local l = mag(a); if l > 42 then a *= 42 / l end
        v += a * dt; l = mag(v); local h = if e > 0 then 25 else 17; if l > h then v *= h / l elseif l < 7 then v *= 7 / (l + 1e-3) end
        b.v = v; b.p = p + v * dt; b.a = a; b.e0 = e; angst = math.max(angst, e); zeige(b, dt, a, e)
    end
    s.laut -= dt
    if angst > 0.25 and s.laut <= 0 then s.laut = 6; audio:play("vogelschwarm", { pos = c, vol = clamp(#s.b / 70, 0.3, 1), pitch = rand(0.94, 1.06), range = 140 }) end
end

-- Aufgescheucht: n Vögel brechen an `ort` aus der Deckung, steigen und ziehen davon
function M.scheuche(ort, richtung, n, o)
    o = o or {}; M.knall = { ort, 30 }; M.knall_t = 0.5
    local s = { b = {}, t = 0, r = norm(richtung + UP * 0.55), leben = o.leben or 14 }
    for i = 1, math.max(1, floor((n or 14) * M.dichte)) do
        local b = vogel("vogel", ort + v3(rand(-3, 3), rand(0, 1.5), rand(-3, 3)), norm(v3(rand(-1, 1), rand(0.6, 1.6), rand(-1, 1))) * rand(5, 9), o.farbe or { 0.018, 0.018, 0.022 }, (o.groesse or 1.1) * rand(0.9, 1.1)); b.k = rand(0, 20); b.warte = rand(0, 0.7); s.b[i] = b
        b.e[b.i].visible = false
    end
    M.fliehende = M.fliehende or {}; table.insert(M.fliehende, s)
    audio:play("vogelschwarm", { pos = ort, vol = clamp((n or 14) / 40, 0.3, 0.8), pitch = 1.05, range = 100 }); return s
end
local function flieh_tick(s, dt)
    s.t += dt
    for _, b in s.b do
        if b.warte > 0 then b.warte -= dt; if b.warte <= 0 then b.e[b.i].visible = true end continue end
        local z = s.r * 15 + v3(sin(s.t * 1.1 + b.k) * 5, sin(s.t * 1.7 + b.k * 2) * 2 - math.min(s.t, 6) * 0.8, cos(s.t * 0.9 + b.k * 1.4) * 5); local a = (z - b.v) * 1.1
        b.v += a * dt; b.p += b.v * dt; zeige(b, dt, a, clamp(1.4 - s.t * 0.25, 0, 1))
    end
    return s.t < s.leben
end

-- Reiher: zwei Flügel mit eigenem, langsamem Schlag. weg = Punkte des Zuges
function M.reiherzug(punkte, n, o)
    o = o or {}
    local z = { w = punkte, s = 0, b = {}, l = {} }; local L = 0
    for i = 2, #punkte do z.l[i] = L; L += mag(punkte[i] - punkte[i - 1]); z.l[i] = L end z.l[1] = 0; z.L = L
    for i = 1, n or 3 do
        local f = { 0.42, 0.45, 0.48, 1 }; local e = world:spawn{ model = "reiher", pos = punkte[1], rt = false, wind = false, tint = f, scale = o.groesse or 1.15 }
        local l, r = world:spawn{ model = "reiher_l", rt = false, wind = false, tint = { 0.20, 0.22, 0.25, 1 }, scale = o.groesse or 1.15 }, world:spawn{ model = "reiher_r", rt = false, wind = false, tint = { 0.20, 0.22, 0.25, 1 }, scale = o.groesse or 1.15 }
        z.b[i] = { e = { e, l, r }, zur = (i - 1) * 3.4 + rand(0, 1), quer = (if i % 2 == 0 then 1 else -1) * floor(i / 2) * 2.2 + rand(-0.4, 0.4), ph = rand(0, tau), g = rand(0, 5), hoch = rand(-0.5, 0.5) }
    end
    table.insert(M.reiher, z); return z
end
local function auf(z, s) local i = 2; while i < #z.w and s > z.l[i] do i += 1 end local n = #z.w; local a, b = z.w[i - 1], z.w[i]; local u = clamp((s - z.l[i - 1]) / math.max(z.l[i] - z.l[i - 1], 0.1), 0, 1); local c, d = z.w[math.max(i - 2, 1)], z.w[math.min(i + 1, n)]
    local u2, u3 = u * u, u * u * u; return (b * 2 + (a - c) * 0) * 0 + a * (2 * u3 - 3 * u2 + 1) + (b - c) * 0.5 * (u3 - 2 * u2 + u) + b * (3 * u2 - 2 * u3) + (d - a) * 0.5 * (u3 - u2) end
local function reiher_tick(z, dt)
    z.s += 8.6 * dt
    for _, b in z.b do
        local s = math.max(z.s - b.zur, 0); local p, q = auf(z, s), auf(z, s + 1.5); local r = norm(q - p + v3(0, 0, 1e-4)); local seit = cross(r, UP)
        b.g -= dt; if b.g < -1.6 then b.g = rand(3, 7) end
        b.kr = damp(b.kr or 1, if b.g > 0 then 1 else 0.06, 3, dt); b.ph += dt * tau * 1.55
        local f = sin(b.ph) + 0.18 * sin(2 * b.ph); p += seit * b.quer + UP * (b.hoch - f * 0.09 * b.kr); local y, n = atan2(-r.x, -r.z) * grad, math.asin(clamp(r.y, -1, 1)) * grad
        local w = 7 + f * 34 * b.kr
        for i, e in b.e do e.pos = p; e.visible = z.s > b.zur and s < z.L - 1; e:rotate(y, n + (if i > 1 then cos(b.ph) * -9 * b.kr else 0), if i == 1 then 0 elseif i == 2 then -w else w) end
    end
    return z.s < z.L + 14
end

-- Segler: jagen in weiten Schleifen an einer Klippe entlang
function M.klippe(ort, n, o)
    o = o or {}
    for i = 1, floor((n or 8) * M.dichte + 0.5) do
        local b = vogel("segler", ort, v3(0, 0, 1), o.farbe or { 0.025, 0.022, 0.02 }, rand(1.25, 1.6)); b.m = ort; b.w = v3(rand(0.55, 0.95), rand(0.5, 1.1), rand(0.6, 1.0)) * (if rand() < 0.5 then -1 else 1); b.gr = v3(rand(9, 17), rand(3, 8), rand(9, 17)) * (o.weite or 1); b.k = rand(0, 40); table.insert(M.segler, b)
    end
end
local function segler_tick(b, dt)
    local t = time.now + b.k; local w, g = b.w, b.gr; local p = b.m + v3(g.x * sin(t * w.x + b.k), g.y * sin(t * w.y * 1.3 + b.k * 2), g.z * cos(t * w.z + b.k * 0.7)); local v = (p - b.p) / math.max(dt, 1e-3); if mag(v) > 45 then v = b.v end
    local a = (v - b.v) / math.max(dt, 1e-3); b.p, b.v = p, v; zeige(b, dt, a, if v.y > 3 then 0.6 else 0)
end

-- ---------------------------------------------------------------- Drachen in der Ferne
-- g = { mitte (Höhe der Runde), radius, art = "drache" | "lindwurm", tempo }. Sie ziehen Runden, mal höher, mal tiefer, durch Wolken und hinter Gipfel
function M.fern(g)
    local art = g.art or (if #M.ferne % 2 == 0 then "drache" else "lindwurm"); local m, R, sinn = g[1] or g.mitte, g[2] or g.radius or 60, if rand() < 0.5 then -1 else 1; local w = rand(0, tau)
    -- Aus der Ferne genügt ein gröberer Leib
    local A = table.clone(if art == "lindwurm" then wurm.ART else flug.SCHLANGE); A.punkte = floor(A.punkte * 0.55); A.hals = 3
    local d = flug.neu(world:spawn{ name = art, character = art, glow = 1, pos = m, tags = { "himmel" }, tint = g.farbe, scale = g.groesse }, { v = g.tempo or (if art == "lindwurm" then 22 else 28), still = true, art = A }); d.fern = true
    local function runde(n) local P = {}; for i = 1, n do w += sinn * tau / 5 * rand(0.8, 1.15); local r = R * rand(0.75, 1.25); P[i] = { m + v3(cos(w) * r, rand(-0.24, 0.3) * R, sin(w) * r), d.v0 * rand(0.85, 1.2) } end return P end
    d.nachschub = function() d:fliege(runde(5)) end
    d:fliege(runde(6), { neu = true, v = d.v0 }); table.insert(M.ferne, d); return d
end

-- ---------------------------------------------------------------- Laub und Pollen
local function luft(dt)
    local L = M.laub * M.dichte; if L <= 0 then return end
    local k = cam.pos; local r = norm(flat(cam.target - k) + v3(0, 0, 1e-3)); local w = norm(v3(0.5, 0, 0.35)) * (0.4 + world.env.wind)
    if rand() < dt * 9 * L then
        local p = k + r * rand(4, 26) + cross(r, UP) * rand(-14, 14) + UP * rand(-1, 7)
        fx:burst{ kind = "glut", pos = p, count = 1, area = v3(3, 2, 3), vel = w * 0.5, spread = 0.35, size = rand(0.004, 0.008), life = rand(4, 8), drag = 0.3, wind = 0.5, color = { 0.5, 0.42, 0.24, 0.5 } }
    end
    if rand() < dt * 1.5 * L then
        local p = k + r * rand(6, 24) + cross(r, UP) * rand(-14, 14) + UP * rand(5, 12) - w * 3
        fx:burst{ kind = "brocken", pos = p, count = 1, vel = w * rand(0.8, 1.8) - UP * 0.5, spread = 0.5, size = rand(0.018, 0.032), life = 9, gravity = 0.55, drag = 0.8, wind = 1.1, color = if rand() < 0.5 then { 0.32, 0.18, 0.05, 1 } else { 0.16, 0.20, 0.06, 1 } }
    end
end

-- ---------------------------------------------------------------- Verwaltung
-- o = { dichte = 1, gipfel = { { v3, radius, art = … } … }, voegel = 90, schwarm = { mitte, radius }, klippen = { { v3, zahl } … }, reiher = { { v3 … } … }, scheu = { { ort, richtung, zahl } … }, laub = 1 }
function M.start(o)
    o = o or {}; M.ende(); M.dichte = o.dichte or 1; M.laub = o.laub or 1
    for i, g in o.gipfel or {} do if i <= math.max(1, math.ceil(#o.gipfel * M.dichte)) then M.fern(g) end end
    if o.schwarm then M.schwarm{ mitte = o.schwarm[1], radius = o.schwarm[2], zahl = o.voegel or 90, weite = o.schwarm[3] or 11 } end
    for _, k in o.klippen or {} do M.klippe(k[1], k[2]) end
    M.zuege, M.zug_t = o.reiher, 6; M.scheu = {}
    -- Verstecke: Vögel, die auffliegen, wenn ein Drache oder jemand Schnelles nah vorbeikommt
    for i, s in o.scheu or {} do M.scheu[i] = { s[1], s[2], s[3] or 14, ruhe = 0 } end
end
function M.ende()
    for _, s in M.schwaerme do for _, b in s.b do weg(b) end end
    for _, s in M.fliehende or {} do for _, b in s.b do weg(b) end end
    for _, b in M.segler do weg(b) end
    for _, z in M.reiher do for _, b in z.b do for _, e in b.e do if e.alive then e:remove() end end end end
    for _, d in M.ferne do flug.weg(d) end
    M.schwaerme, M.reiher, M.segler, M.ferne, M.fliehende, M.scheu = {}, {}, {}, {}, {}, {}
end
function M.tick(dt)
    flug.update(dt); if dt <= 0 then return end
    dt = math.min(dt, 0.05); gefahren()
    if M.knall then M.knall_t -= dt; if M.knall_t <= 0 then M.knall = nil end end
    for _, s in M.schwaerme do schwarm_tick(s, dt) end
    for i = #(M.fliehende or {}), 1, -1 do local s = M.fliehende[i]; if not flieh_tick(s, dt) then for _, b in s.b do weg(b) end table.remove(M.fliehende, i) end end
    for i = #M.reiher, 1, -1 do local z = M.reiher[i]; if not reiher_tick(z, dt) then for _, b in z.b do for _, e in b.e do e:remove() end end table.remove(M.reiher, i) end end
    for _, b in M.segler do segler_tick(b, dt) end
    for _, s in M.scheu or {} do
        s.ruhe -= dt
        if s.ruhe <= 0 then for _, g in schreck do if mag(g[1] - s[1]) < g[2] * 1.1 then s.ruhe = 45; M.scheuche(s[1], s[2], s[3]); break end end end
    end
    if M.zuege and #M.zuege > 0 then M.zug_t -= dt; if M.zug_t <= 0 then M.zug_t = rand(28, 50); M.reiherzug(M.zuege[floor(rand(1, #M.zuege + 0.999))], floor(rand(2, 4.9))) end end
    luft(dt)
end

-- ---------------------------------------------------------------- Regie
local function schlange(o) local d = flug.neu(world:spawn{ name = o.name or "drache", character = "drache", glow = 1, pos = { 0, 400, 0 } }, { v = o.v or 50, saat = o.saat }); return d end
local function fluegler(o) return wurm.neu(world:spawn{ name = o.name or "lindwurm", character = "lindwurm", glow = 1, pos = { 0, 400, 0 } }, { v = o.v or 26, saat = o.saat }) end
local function neu(o, art) return if (o.art or art) == "lindwurm" then fluegler(o) else schlange(o) end
-- Nach der letzten Bahn verschwindet er, `danach` wird gerufen
local function abgang(d, o) d.nachschub = function() d.nachschub = nil; go(function() while d:rest() > 4 do wait(0) end if o.danach then o.danach(d) end if not o.bleibt then flug.weg(d) end end) end end

-- Feuerstrahl: heller Kern, der sich zu Rauch ausdehnt, darin Funken
local JADE, GLUT = { 0.45, 3.4, 1.9 }, { 4.6, 1.6, 0.35 }
local function strahl(p, ri, n, f, g, v)
    fx:burst{ kind = "staub", pos = p, count = n, vel = ri * v, spread = v * 0.05, size = 0.15 * g, grow = 7, life = 0.46, drag = 0.5, color = { f[1] * 0.9, f[2] * 0.9, f[3] * 0.9, 0.22 } }
    fx:burst{ kind = "staub", pos = p + ri * 1.2, count = math.ceil(n * 0.5), vel = ri * v * 0.8, spread = v * 0.09, size = 0.42 * g, grow = 3.6, life = 0.62, drag = 1.0, gravity = -2.5, color = { f[1] * 0.16, f[2] * 0.16, f[3] * 0.16, 0.07 } }
    fx:burst{ kind = "glut", pos = p + ri * 0.8, count = math.ceil(n * 0.6), vel = ri * v * 0.85, spread = v * 0.15, size = 0.014 * g, life = 1.1, drag = 0.8, gravity = -1, color = { f[1] * 1.3, f[2] * 1.3, f[3] * 1.3, 1 } }
end
local R = {}
-- (a) Tiefflug über den Spieler von hinten. ort, richtung, hoehe = 8, v = 70, weg = eigene Punkte statt der geraden Linie (letzter = Ausgang)
function R.vorbei(o)
    local d = neu(o, "drache"); local z, r = o.ort or cam.pos, norm(flat(o.richtung or v3(0, 0, -1))); local q = cross(r, UP) * (o.seite or 1); local v, h = o.v or 70, o.hoehe or 8.5
    -- Nach dem Überflug bremst er im Steigen und zieht quer durchs Bild: erst da sieht man ihn in voller Länge
    local w = o.weg or { { z - r * 210 + q * 46 + UP * 74, v * 0.8 }, { z - r * 95 + q * 20 + UP * 34, v * 0.95 }, { z - r * 22 + q * 3 + UP * (h + 3), v }, { z + r * 14 - q * 1.5 + UP * h, v }, { z + r * 48 - q * 1 + UP * (h + 2), v * 0.88 }, { z + r * 74 - q * 10 + UP * (h + 14), v * 0.68 }, { z + r * 98 - q * 6 + UP * (h + 36), v * 0.48 }, { z + r * 100 + q * 32 + UP * (h + 52), v * 0.42 }, { z + r * 82 + q * 74 + UP * (h + 58), v * 0.45 }, z + r * 10 + q * 240 + UP * (h + 100) }
    d:fliege(w, { neu = true, v = v * 0.85 }); d.blick = nil; abgang(d, o)
    if o.ruf ~= false then go(function() while d.e.alive and mag(d.p and d.p[1] - z or v3(999, 0, 0)) > 120 do wait(0) end if d.e.alive then d:bruelle(1.6) end end) end
    return d
end
-- (b) Sturz zwischen Felsen hindurch und Abfangen. durch = { Punkte } von oben nach unten, tief = v3 des tiefsten Punkts, hinaus = v3
function R.sturz(o)
    local d = neu(o, "drache"); local v = o.v or 68; local w = {}
    if o.von then w[1] = { o.von, 26 } end
    for i, p in o.durch do w[#w + 1] = { p, lerp(26, v, i / #o.durch) } end
    if o.tief then w[#w + 1] = { o.tief, v } end
    for i, p in o.hinaus or {} do w[#w + 1] = { p, lerp(v * 0.85, 30, i / #o.hinaus) } end
    d:fliege(w, { neu = true, v = 26 }); abgang(d, o)
    if d.art == wurm.ART then go(function() while d.e.alive and (not d.p or d.p[1].y > (o.tief or w[#w][1]).y + 22) do d.stuerzen = if d.v > 28 then 1 else 0; wait(0) end d.stuerzen = 0; if d.e.alive then d.schlagen = 1; wait(2); d.schlagen = nil end end) end
    return d
end
-- (c) Zwei Drachen kämpfen in der Ferne und lösen sich. ort, radius = 34, dauer = 16, fort = { v3, v3 } (Richtungen, in die sie abziehen)
function R.kampf(o)
    local m, r, T = o.ort, o.radius or 34, o.dauer or 16; local a, b = schlange{ v = 30, name = "kampf_a" }, fluegler{ v = 28, name = "kampf_b" }
    a.boen, b.boen = 1.6, 1.6
    local w0 = rand(0, tau); local fort = o.fort or { v3(-1, 0.25, -0.6), v3(1, 0.35, -0.3) }
    local A, B = v3(cos(w0), 0, sin(w0)), v3(-cos(w0), 0, -sin(w0))
    -- Aufeinander zu, dann umeinander: gleiche Drehung, halbe Runde versetzt, dabei sinken sie
    -- Jeder Bogen hängt am Winkel: die Bahnen kreuzen sich in der Höhe, erst fallen sie, dann schrauben sie sich hoch
    local function bogen(w, s) local R_ = r * (0.78 + 0.26 * sin(w * 1.7 + s)); return { m + v3(cos(w) * R_, r * 0.55 * sin(w * 0.8 + s * 0.5) + 6 * sin(w * 1.9), sin(w) * R_), 30 } end
    local function kreisen(d, w, s, vor) local function mehr(n) local P = {}; for i = 1, n do w += 0.62; P[i] = bogen(w, s) end return P end
        local P = mehr(8); table.insert(P, 1, vor); d:fliege(P, { neu = true, v = vor[2] }); d.nachschub = function() d:fliege(mehr(6)) end end
    kreisen(a, w0, 0, { m + A * r * 5 + UP * 30, 34 }); kreisen(b, w0 + math.pi, 2.4, { m + B * r * 5 + UP * 22, 29 })
    a.blick = function() return b.p[3] end; b.blick = function() return a.p[6] end
    local stand = { a, b, fertig = false }
    go(function()
        local t, biss = 0, 0
        while t < T and a.e.alive and b.e.alive do
            local dt = time.dt; t += dt; biss -= dt
            -- Im Takt halten: wer vorauseilt, wartet, damit sie sich gegenüber bleiben
            local wa, wb = atan2(a.p[1].z - m.z, a.p[1].x - m.x), atan2(b.p[1].z - m.z, b.p[1].x - m.x); local f = (wa - wb) % tau - math.pi
            if mag(flat(a.p[1] - m)) < r * 1.6 then a.eile = clamp(1 - f * 0.5, 0.6, 1.5); b.eile = clamp(1 + f * 0.5, 0.6, 1.5) end
            local l = mag(a.p[1] - b.p[8])
            if biss <= 0 and (l < r * 1.1 or t > 4) then
                biss = rand(2.0, 3.6); local w, z = if rand() < 0.5 then a else b, nil; z = if w == a then b else a
                w:bruelle(0.9); local q = z.p[floor(#z.p * 0.25)]; local p, ri = w:kopf(); z.o[4] += norm(q - p) * 1.2; for j = 2, floor(#z.p * 0.6) do z.ov[j] += norm(q - p) * rand(6, 12) end z.rv[6] += rand(-3, 3)
                for _ = 1, 16 do strahl(p, ri, 6, if w == a then JADE else GLUT, 1.6, 30); p, ri = w:kopf(); wait(0.04) end
            end
            wait(0)
        end
        for i, d in { a, b } do d.blick = nil; d.eile = 1; local f = norm(fort[i]); d:fliege{ { d.p[1] + f * 60, 40 }, { d.p[1] + f * 190 + UP * 10, 40 }, d.p[1] + f * 420 + UP * 40 }; abgang(d, o) end
        stand.fertig = true
    end)
    return stand
end
-- (d) Landung auf einem Fels, Brüllen, Abflug. ort = Fläche oben auf dem Fels, richtung = Blick beim Landen, blick = wen er anbrüllt, dauer = Sitzzeit, fort = Punkte des Abflugs
function R.landung(o)
    local d = fluegler(o); local f = norm(flat(o.richtung))
    go(function()
        wurm.lande(d, o.ort, f, { neu = true, hoch = o.hoch, falten = 0.8 })
        d.sitzt = true; d.blick = o.blick or o.ort + f * 20; wait(0.4); d.ducken = 0.5; wait(0.35)
        -- Er reißt sich hoch, die Flügel fahren halb auf, der Kopf fegt beim Brüllen von einer Seite zur anderen
        d.ducken = 0; d.recken = 1; d.falten = 0.34; d:bruelle(2.8, { runter = true }); local b, q0 = d.blick, cross(f, UP)
        if type(b) == "vector" then d.blick = function(x) return b + q0 * (mag(b - o.ort) * 0.38 * sin(x.uhr * 1.9)) end end
        wait(3.1); d.blick = b; d.recken = 0; d.falten = 0.86
        wait(o.dauer or 1.5); d.blick = nil; d.sitzt = false
        local q = cross(f, UP); wurm.starte(d, o.fort or { { o.ort + f * 24 + UP * 5, 17 }, { o.ort + f * 60 + UP * 12 + q * 8, 21 }, { o.ort + f * 130 + UP * 40 + q * 40, 23 }, o.ort + f * 200 + UP * 80 + q * 130 })
        abgang(d, o)
    end)
    return d
end
-- Löst ein Stück aus: was = "vorbei" | "sturz" | "kampf" | "landung". Gibt den Drachen zurück (beim Kampf { a, b }), danach = Funktion am Ende
function M.regie(o) local f = R[o.was]; if not f then error(`regie: unknown piece "{o.was}", use vorbei, sturz, kampf or landung`) end return f(o) end

-- ---------------------------------------------------------------- Zweite Stufe des Endkampfs. d = Drache aus drachenflug (oder nil: neuer), a = Kampfplatz { mitte, radius = 20, loch = Mitte der Öffnung, sinn }
local function platz(a) return a.mitte or v3(0, 0, 0), a.radius or 20, a.sinn or 1 end
local function rund(m, r, w, h) return v3(m.x + cos(w) * r, m.y + h, m.z + sin(w) * r) end
-- Achse der Öffnung (Einheitsvektor nach oben hinaus). Ohne a.achse zeigt der Schacht von der Mitte des Platzes zur Öffnung, so fällt auch das Licht
local function schacht(a) local m = platz(a); local l = a.loch or m + UP * 45; return l, a.achse or norm(l - m) end
local function broesel(l, ax, n, weite, hinab)
    local u = norm(cross(ax, if math.abs(ax.x) < 0.9 then v3(1, 0, 0) else v3(0, 0, 1))); local w = cross(ax, u)
    for i = 1, n do local q = rand(0, tau); local aus = u * cos(q) + w * sin(q); local p = l + aus * weite * rand(0.88, 1.08)
        fx:burst{ kind = "brocken", pos = p, count = 6, area = v3(0.8, 0.5, 0.8), vel = aus * -2.5 - UP * hinab, spread = 3, size = rand(0.05, 0.22), life = 3.4, gravity = 9.8, drag = 0.1, color = { 0.20, 0.19, 0.18, 1 } }
        fx:burst{ kind = "staub", pos = p, count = 5, area = v3(1.8, 0.8, 1.8), vel = -UP * rand(1, 7) - aus * rand(0, 3), spread = 3, size = rand(0.3, 0.8), grow = 7, life = rand(2.5, 4.5), gravity = 1, drag = 1, color = { 0.40, 0.38, 0.35, 0.075 } } end
end
-- Durch die Decke herein: längs durch die Öffnung, abfangen, auf den Kreis. Wartet nicht. Kreist danach weiter, bis etwas anderes kommt
function M.einbruch(a, d)
    local m, r, sinn = platz(a); local l, ax = schacht(a); d = d or schlange{ v = 34, name = "drache" }; d.platz = a
    -- Schräger Schacht: weiter in die Richtung, in die er zeigt. Senkrechter: nach a.winkel
    local schraeg = mag(flat(ax)) > 0.1; local w = a.winkel or if schraeg then atan2(-ax.z, -ax.x) else -math.pi / 2; local aus = v3(cos(w), 0, sin(w))
    d:fliege({ { l + ax * 66 - aus * (if schraeg then 0 else 34), 26 }, { l + ax * 30 - aus * (if schraeg then 0 else 7), 34 }, { l + ax * 4, 42, ruf = function()
        flug.beben(1.0); audio:play("drache_vorbei", { pos = l, vol = 1, pitch = 0.75, range = 200 }); broesel(l, ax, 26, 7, 3)
    end }, { l - ax * 16, 44 }, { m + aus * r * 0.35 + UP * 13, 42 }, { rund(m, r * 0.8, w + sinn * 0.35, 8), 34 }, { rund(m, r, w + sinn * 1.1, 6.5), 26 } }, { neu = true, v = 26 })
    M.kreise(d, { gleich = true })
    go(function() while d.e.alive and (not d.p or d.p[1].y > l.y - 12) do wait(0) end if d.e.alive then d:bruelle(2.2) end end)
    return d
end
-- Um den Kampfplatz ziehen, 6 bis 12 m hoch. o = { v = 19, unten = 6, oben = 12, schau = Wesen }
function M.kreise(d, o)
    o = o or {}; local m, r, sinn = platz(d.platz or {}); local v = o.v or 19
    local function runde()
        local p = d.bahn and d.modus == "bahn" and d.bahn.P[#d.bahn.P] or d.p[1]; local w = atan2(p.z - m.z, p.x - m.x); local P = {}; local hoch = 0
        -- Aus dem Stand erst steil hoch und hoch über das Ziel hinweg, sonst schleift der Leib durch Spieler und Kamera, dann in der Richtung auf den Kreis, in die der Kopf ohnehin zeigt
        if d.modus ~= "bahn" then
            local r = norm(d.p[1] - d.p[4]); local f = norm(flat(r)); local vorn = p + f * 12 + UP * math.max(13 - (p.y - m.y), 5); local quer = p.x * r.z - p.z * r.x; sinn = if quer >= 0 then 1 else -1; if d.platz then d.platz.sinn = sinn end
            w = atan2(vorn.z - m.z, vorn.x - m.x) - sinn * 0.25; P[1] = { p + f * 3.5 + UP * math.max(8.5 - (p.y - m.y), 3), v * 0.7 }; P[2] = { vorn, v * 0.85 }; hoch = 6
        end
        for i = 1, 6 do w += sinn * 0.95; P[#P + 1] = { rund(m, r * rand(0.92, 1.05), w, hoch / i + lerp(o.unten or 6, o.oben or 12, 0.5 + 0.5 * sin(w * 1.5 + d.saat)) - m.y * 0), v } end return P
    end
    d.schau = o.schau; d.blick = o.schau; d.v0 = v
    d.nachschub = function() d:fliege(runde()) end
    if not o.gleich then d:fliege(runde()) end
    return d
end
-- Leib liegt in einer Spirale am Rand, der Hals steigt auf und kommt vor das Ziel. Gibt die Haltung für d:halte
local function lauern(d, kopf, blick, hoch)
    local m, r, sinn = platz(d.platz or {})
    return function(_, t)
        local k = if type(kopf) == "function" then kopf() else kopf; local z = if type(blick) == "function" then blick() else blick
        local zu = norm(flat(z - k) + v3(0, 0, 1e-3)); local at = v3(0, sin(t * 1.3) * 0.22, 0); local q = cross(zu, UP)
        -- Vom Kopf zurück und hinauf, dann im Bogen an den Rand und dort um den Platz
        local a = k - zu * 3.4 + UP * 0.9; local b = k - zu * 7.0 + UP * (hoch or 4.6) + q * 0.8 * sin(t * 0.7); local w0 = atan2(b.z - m.z, b.x - m.x); local P = { k + at, a + at, b + at * 0.6 }
        local rb = mag(flat(b - m)); for i = 1, 5 do local w = w0 - sinn * (0.10 + 0.36 * i); P[#P + 1] = rund(m, lerp(rb, r * 1.05, smooth(i / 2.2)), w, lerp(k.y - m.y + (hoch or 4.6), 5.4 + 1.6 * sin(i * 1.4 + t * 0.5), smooth(i / 2.5))) end
        return flug.haltung(P, d.art.laenge, d.art.punkte)
    end
end
-- Atem: der Kopf hält vor dem Ziel, die Kehle glüht auf, dann der Strahl. ziel = Wesen oder Ort. o = { abstand = 9, hoehe = 2.6, laden = 1.3, dauer = 2.6, schwenk = 14 (Grad), treffer = f(d, dt) }
-- Wartet bis zum Ende. Währenddessen d.atmet = 0…1, d.atem = { von, richtung, laenge }
function M.atem(d, ziel, o)
    o = o or {}; local ort = function() return if type(ziel) == "vector" then ziel else ziel.pos end
    local m = platz(d.platz or {}); local z = ort(); local ab, h = o.abstand or 9, o.hoehe or 2.6
    -- Der Kopf kommt von dort, wo er gerade ist, aber nie von außerhalb des Platzes
    local r = norm(flat((d.p and d.p[1] or m) - z) + v3(0, 0, 1e-3)); local k = z + r * ab + UP * h
    d.nachschub = nil; d.blick = function() return ort() + UP * 1.1 end
    d:halte(lauern(d, k, ort, 4.6), { weich = o.weich or 2.4 }); d.schwebe = 0.35
    local licht = world:spawn{ name = "glut", light = { color = { 0.25, 1.0, 0.62 }, power = 0, radius = 0.5, range = 26 } }
    local folge = true; go(function() while folge and d.e.alive do local p, ri = d:kopf(); licht.pos = p + ri * 0.8; wait(0) end if licht.alive then licht:remove() end end)
    local t0 = 0; while t0 < 2.6 and mag(d.p[1] - k) > 1.6 do t0 += time.dt; wait(0) end
    -- Einatmen: Kopf zurück, Funken ziehen in den Rachen, die Kehle glüht
    audio:play("drache_atem", { pos = d.p[1], vol = 1, range = 120 }); local L = o.laden or 1.3; local t = 0
    while t < L and d.e.alive do
        local dt = time.dt; t += dt; local u = clamp(t / L, 0, 1); d.maul = 0.25 + 0.55 * u; d.nick_ziel = 14 * u; licht.power = 90 * u * u * (0.85 + 0.15 * sin(t * 31)); d.e.glow = 1 + 2.5 * u
        local p, ri = d:kopf()
        if rand() < dt * 90 then local q = p + ri * rand(1, 4) + v3(rand(-2, 2), rand(-1.5, 1.5), rand(-2, 2)); fx:burst{ kind = "glut", pos = q, count = 2, vel = (p - q) * 1.9, spread = 0.2, size = 0.02, life = 0.5, drag = 0, color = { 0.6, 3.2, 1.9, 1 } } end
        if rand() < dt * 40 * u then fx:burst{ kind = "flamme", pos = p - ri * 0.2, count = 1, vel = ri * 1.5 + UP, spread = 0.4, size = 0.4, grow = 0.8, life = 0.4, color = { 0.5, 3.4, 1.9, 0.9 } } end
        wait(0)
    end
    -- Der Strahl schwenkt langsam dem Ziel nach
    audio:play("drache_feuer", { pos = d.p[1], vol = 1, range = 160 }); d.nick_ziel = -6; d.maul = 1; flug.beben(0.5)
    local T = o.dauer or 2.6; t = 0; local hin = ort() + UP * 0.6; local s0 = rand() < 0.5 and -1 or 1
    while t < T and d.e.alive do
        local dt = time.dt; t += dt; hin = damp(hin, ort() + UP * 0.6, o.folgen or 1.1, dt)
        local p = d:kopf(); local q = cross(norm(hin - p), UP); local sch = math.tan(math.rad(o.schwenk or 12)) * mag(hin - p) * cos(t / T * math.pi) * s0; local ri = norm(hin + q * sch - p)
        d.blick = function() return p + ri * 20 end; d.atmet = clamp(t * 5, 0, 1) * clamp((T - t) * 4, 0, 1); d.atem = { von = p, richtung = ri, laenge = 16 }
        licht.power = 160 * d.atmet * (0.85 + 0.15 * sin(t * 47)); d.maul = 0.95 + 0.05 * sin(t * 40)
        local n = floor(170 * dt + rand()); if n > 0 and d.atmet > 0.1 then
            strahl(p + ri * 0.4, ri, n, JADE, 1, 25); if rand() < dt * 45 then fx:burst{ kind = "flamme", pos = p + ri * rand(3, 9), count = 1, vel = ri * 15, spread = 1.5, size = 0.32, grow = 1.4, life = 0.45, color = { 0.3, 2.0, 1.1, 0.7 } } end
        end
        -- Wo der Strahl den Boden trifft, leckt Feuer und Staub
        local tr = world:ray(p + ri, ri, 24); if tr and rand() < dt * 60 then fx:burst{ kind = "flamme", pos = tr.pos + UP * 0.1, count = 2, area = v3(1.2, 0, 1.2), vel = UP * 2 + flat(ri) * 5, spread = 1.5, size = 0.34, grow = 1.0, life = 0.8, drag = 1.5, color = { 0.4, 2.6, 1.5, 0.8 } }; fx:burst{ kind = "staub", pos = tr.pos, count = 1, area = v3(1.5, 0, 1.5), vel = flat(ri) * 5 + UP, spread = 1.5, size = 0.7, grow = 5, life = 2, drag = 1.6, color = { 0.3, 0.42, 0.36, 0.12 } } end
        flug.beben(0.22 * d.atmet); if o.treffer then o.treffer(d, dt) end
        wait(0)
    end
    d.atmet, d.atem = 0, nil; d.maul = 0.3; d.nick_ziel = 0; d.e.glow = 1; folge = false; d.blick = ort; wait(o.nach or 1.2); d.maul = 0
end
-- Steht `p` im Strahl? Kegel mit rund 9° halbem Winkel
function M.im_atem(d, p) local a = d.atem; if not a or (d.atmet or 0) < 0.4 then return false end local r = p - a.von; local s = dot(r, a.richtung); return s > 0 and s < a.laenge and mag(r - a.richtung * s) < 0.6 + s * 0.16 end
-- Schwanzhieb über den Platz in 1 bis 2 m Höhe. o = { von, bis (Winkel in Grad, 0 = +x, 90 = +z), hoehe = 1.4, warnung = 0.9, dauer = 1.5, treffer = f(ort, geschwindigkeit), ziel = Wesen }
-- Wartet bis zum Ende. Vorn hängt der Drache am Rand über dem Platz, der Schwanz holt aus und fegt mit Peitschenschlag durch
function M.fegen(d, o)
    o = o or {}; local m, r, sinn = platz(d.platz or {}); local h = o.hoehe or 1.4
    -- Anker: Rand des Platzes dort, wo der Drache ist
    local w0 = o.anker and math.rad(o.anker) or atan2(d.p[1].z - m.z, d.p[1].x - m.x); local A = rund(m, r * 0.98, w0, 0); local rein = norm(m - A)
    -- Steht das Ziel weiter weg, als der Schwanz reicht, rückt der Drache näher
    if o.ziel then local z = flat(o.ziel.pos - A); local l = mag(z); if l > 18 then A += z * ((l - 18) / l) end; if l > 1 then rein = norm(rein + z / l) end end
    local q = cross(rein, UP)
    local von, bis = o.von or 62, o.bis or -62; local s, was = 0, 0
    d.nachschub = nil; d.blick = o.ziel or d.schau; d.schwebe = 0.3
    local winkel = function(x) return von + (bis - von) * smooth(clamp(x, 0, 1)) end
    local function lage(_, t)
        local P = {}; local at = UP * (sin(t * 1.4) * 0.2)
        -- Vorderleib steht als Bogen über dem Rand, der hintere Teil streckt sich in den Platz
        P[1] = A + rein * 3.5 + UP * 7.2 + at; P[2] = A + rein * 0.4 + UP * 9.0 + at; P[3] = A - rein * 1.6 + UP * 6.4; P[4] = A + rein * 0.6 + UP * 3.2
        for i = 1, 7 do local x = i / 7; local a = math.rad(winkel(s * 1.55 - 0.55 * x)) * (0.35 + 0.65 * smooth(x * 2)); local l = 3 + 27 * x; P[#P + 1] = A + (rein * cos(a) + q * sin(a)) * l + UP * lerp(2.6, h, smooth(x * 1.6)) end
        return flug.haltung(P, d.art.laenge, d.art.punkte)
    end
    d:halte(lage, { weich = 3.2 }); wait(o.warnung or 0.9)
    -- Ausholen: noch ein Stück gegen die Richtung, dann durchziehen
    local T = o.dauer or 1.5; local t = 0; local hit = false
    audio:play("drache_vorbei", { pos = m, vol = 0.9, pitch = 1.15, range = 90 })
    while t < T * 1.15 and d.e.alive do
        t += time.dt; s = clamp(t / T, 0, 1.0) * 1.0
        for _, x in d:leib(0.55, 1) do
            local v = mag(x[2]); if v > 9 and x[1].y < m.y + 3.4 and rand() < time.dt * 16 then local g = v3(x[1].x, m.y + 0.1, x[1].z)
                fx:burst{ kind = "staub", pos = g, count = 2, area = v3(0.8, 0, 0.8), vel = x[2] * 0.25 + UP, spread = 1.4, size = 0.5, grow = 6, life = 1.8, drag = 1.8, color = { 0.36, 0.33, 0.3, 0.06 } }; fx:burst{ kind = "brocken", pos = g, count = 3, vel = x[2] * 0.3 + UP * 2.5, spread = 1.8, size = rand(0.015, 0.045), life = 1.6, gravity = 9.8, color = { 0.24, 0.22, 0.2, 1 } } end
        end
        flug.beben(0.3)
        if o.ziel and o.treffer and not hit then local p, v = d:trifft(o.ziel.pos, 1.8, 0.35, 0.45, 1); if p then hit = true; o.treffer(p, v) end end
        wait(0)
    end
    wait(o.nach or 0.7)
end
-- Hinaus durch die Öffnung und fort. danach wird gerufen, wenn er weg ist
function M.hinaus(d, danach)
    local m, r, sinn = platz(d.platz or {}); local l, ax = schacht(d.platz or {}); local p = d.p[1]; local w = atan2(p.z - m.z, p.x - m.x); d.blick = nil
    -- Anlauf von der Gegenseite, damit er in der Flucht des Schachts steigt
    local zu = flat(ax); local lauf = if mag(zu) > 0.1 then m - norm(zu) * r * 0.45 + UP * 17 else rund(m, r * 0.7, w + sinn * 1.7, 20)
    d.nachschub = nil; d:fliege{ { rund(m, r * 0.95, w + sinn * 0.8, 10), 24 }, { lauf, 28 }, { l - ax * 13, 32 }, { l + ax * 3, 36, ruf = function() flug.beben(0.8); broesel(l, ax, 14, 7, 2) end }, { l + ax * 45, 38 }, l + ax * 120 }
    abgang(d, { danach = danach })
    go(function() wait(1.2); if d.e.alive then d:bruelle(1.6) end end)
end
return M
