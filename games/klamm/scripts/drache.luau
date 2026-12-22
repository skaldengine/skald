-- Der weiße Drache im Kampf. Dünne Schicht über drachenflug.luau: nur diese Datei kennt dessen Schnittstelle.
--   local d = drache.neu()      d:herein()  kommt durch die Öffnung      d:kreist()      d:schweif(boss, act)      d:atem(boss, act)      d:fort()
-- schweif und atem geben ihre Dauer zurück und melden Treffer über kern.
local kern, W, flug = require("kern"), require("wirkung"), require("drachenflug")
local D = {}; D.__index = D
flug.wirkung = 0     -- Laub, Gischt und Furchen gehören nach draußen, in der Höhle macht der Kampf seine Wirkungen selbst
local M = {}
local mag, norm = vector.magnitude, vector.normalize
local OBEN, KREIS = 27, 21
-- Der schräge Schacht in der Decke, dem Tageslicht entlang: Mitte und Richtung hinaus
local LOCH, HINAUS = v3(22, 45, -13.8), v3(0.424, 0.866, -0.265)
function M.neu() return setmetatable({}, D) end
-- Ein unsichtbarer Punkt am Kopf, dem Einstellungen folgen können: look = "drachenblick"
local punkt = nil
function M.update(dt)
    flug.update(dt)
    punkt = punkt or world:find("drachenblick") or world:spawn{ name = "drachenblick", pos = { 0, 30, -4 }, light = { power = 0, range = 0.1 } }
    local d = flug.liste[1]; punkt.pos = if d and d.p then d.p[4] else kern.mitte + v3(0, 38, -4)
end
function D:da() return self.d ~= nil end
function D:weg() self.tut = nil; if self.lauf then stop(self.lauf); self.lauf = nil end; if self.d then flug.weg(self.d); self.d = nil end end
local function wesen(self, v)
    self:weg()
    self.d = flug.neu(world:spawn{ name = "drache", character = "drache", pos = { 0, 120, 0 }, glow = 1.2, snow = 0 }, { v = v or 22, saat = rand(0, 50) })
    return self.d
end
-- Kreisbahn hoch in der Halle, endlos
local function runde(self, w, n)
    local p = {}
    for i = 1, n do w += 34 * self.rechts; p[i] = { kern.mitte + dir_of(w) * (KREIS + 3 * math.sin(w * 0.031)) + UP * (OBEN + 3.5 * math.sin(w * 0.017)), 21 } end
    self.w = w; return p
end
function D:kreist()
    local d = self.d; if not d then return end
    local k = d:kopf(); self.rechts = self.rechts or 1; self.w = yaw_to(kern.mitte, k)
    d.nachschub = function(x) x:fliege(runde(self, self.w, 6)) end
    d:fliege(runde(self, self.w, 8)); d.blick = nil
end
-- Herab durch die Öffnung, einmal tief hinter dem Boss vorbei, dann hinauf in den Kreis
function D:herein()
    local d = wesen(self, 34); self.rechts = 1; local m = kern.mitte
    d:fliege({ { LOCH + HINAUS * 66, 34 }, { LOCH + HINAUS * 30, 38 }, { LOCH + HINAUS * 4, 42, ruf = function() W.beben(1.0); W.klang("drache_vorbei", LOCH, { pitch = 0.75, range = 200 }); if M.durchbruch then M.durchbruch() end end },
        { LOCH - HINAUS * 16, 42 }, { m + v3(-5, 13.5, 1), 38 }, { m + v3(-19, 11, -6), 30 }, { m + v3(-12, 9.5, -20), 25 }, { m + v3(7, 10, -21), 22 }, { m + v3(22, 16, -12), 22 }, { m + v3(24, 24, 8), 22 } }, { neu = true, v = 34 })
    d.nachschub = function(x) self.w = yaw_to(m, (x:kopf())); x:fliege(runde(self, self.w, 6)) end
end
function D:fort(neu)
    if neu then wesen(self, 24) end
    local d = self.d; if not d then return end
    if self.lauf then stop(self.lauf); self.lauf = nil end; self.tut = nil; d.maul = 0
    local m = kern.mitte; d.nachschub = function() self:weg() end
    d:fliege({ { m + v3(-21, 9, 6), 24 }, { m + v3(-17, 12, -12), 24 }, { m + v3(0, 19, -19), 24 }, { LOCH - HINAUS * 17, 25 }, { LOCH, 28 }, { LOCH + HINAUS * 30, 34 }, { LOCH + HINAUS * 90, 42 }, LOCH + HINAUS * 170 }, { neu = neu, v = 24 })
end
-- Orun weicht im Rauch an den Rand aus, neben den Drachen
local function beiseite(b, w, seite)
    local p = kern.mitte + dir_of(w + 27 * seite) * 15.6; p = v3(p.x, world:ground(p.x, p.z), p.z); local e = b.e
    W.rauch(e.pos + UP * 2.2, 40); W.klang("jadefeuer_stoss", e.pos, { range = 80 }); e:teleport(p, yaw_to(p, b.h.e.pos)); W.rauch(p + UP * 2.2, 40)
end
-- Der Schweif fegt über den Boden, hin und nach kurzem Atem zurück. Dünn an der Spitze (springen), dick am Ansatz (rollen)
function D:schweif(b, act)
    local d = self.d; if not d then return 0 end
    if self.lauf then stop(self.lauf) end
    local h, m = b.h.e, kern.mitte; local w = yaw_to(m, h.pos) + 180 + rand(-25, 25); local seite = if rand() < 0.5 then 1 else -1
    local r = dir_of(w); local fuss = m + r * 20.5; local zwei = rand() < 0.6; local T = { 2.5, 1.15, 0.95, 1.05 }; local dauer = T[1] + T[2] + (if zwei then T[3] + T[4] else 0)
    local arm, hoch, schnell = -62 * seite, 6, 0
    d.nachschub = nil
    d:halte(function(_, t)
        local a = dir_of(w + 180 + arm); local z = dir_of(w + 180 + arm - clamp(schnell * 0.10, -26, 26)); local z2 = dir_of(w + 180 + arm - clamp(schnell * 0.2, -46, 46))
        return flug.haltung({ m + r * 30 + UP * (13 + math.sin(t * 1.3) * 0.5), m + r * 34 + UP * 15.5, m + r * 31 + UP * 9, fuss + r * 3 + UP * (3.2 + hoch * 0.35), fuss + a * 5 + UP * (1.0 + hoch * 0.6), fuss + (a + z) * 6.5 + UP * (0.62 + hoch), fuss + (z + z2) * 10.5 + UP * (0.40 + hoch * 1.15), fuss + z2 * 29 + UP * (0.3 + hoch * 1.2) }, 41.6, 38)
    end, { weich = 2.6 })
    d.blick = h.pos
    self.lauf = go(function()
        d:bruelle(1.6); wait(0.55); beiseite(b, w, seite)
        local t = 0.55; while t < T[1] - 0.45 do t += time.dt; d.blick = h.pos; wait(0) end
        -- Der Schweif holt aus, sinkt, fegt
        W.klang("drache_vorbei", fuss, { range = 120 }); tween(0.45, function(k) hoch = 6 * (1 - k); arm = (-62 - 8 * math.sin(k * math.pi)) * seite end)
        W.staub(fuss + dir_of(w + 180 + arm) * 14, 30, 0.6, 4)
        local fege = function(von, bis, s)
            local q, hat, alt = 0, false, von; local vz = if bis > von then 1 else -1
            kern.gefahr(s, function(x, v) if dist(x, fuss) < 1 then return false end local k = clamp(q + v / s, 0, 1); local dw = wrap(yaw_to(fuss, x) - (w + 180 + lerp(von, bis, k * k * (3 - 2 * k)))) * vz; return dw > -14 and dw < 4 and dist(x, fuss) < 29 end) kern.merke("schweif", "schlag"); W.klang("glefe_schwung", m, { pitch = 0.5, range = 120 })
            while q < 1 do
                local dt = time.dt; q = math.min(1, q + dt / s); arm = lerp(von, bis, q * q * (3 - 2 * q)); schnell = (arm - alt) / math.max(dt, 1e-4); alt = arm
                local l = d:leib(0.55, 1); for _ = 1, 5 do local x = l[math.floor(rand(1, #l + 0.99))]; local p = v3(x[1].x, 0.1, x[1].z); if mag(flat(p)) < 21 then W.staub(p, 2, 0.45, 2.4); if rand() < 0.4 then W.steine(p, 2, 4) end end end
                W.beben(0.14)
                if not hat then local p, v = d:trifft(h.pos, 1.7, 0.25, 0.5, 1); if p then hat = true; kern.treffen(b.h.f, b.f, act, h.pos + UP * 0.9, norm(flat(dir_of(w + 180 + arm + 90 * (if bis > von then 1 else -1))) + v3(0, 0, 0.001))) end end
                wait(0)
            end
            schnell = 0
        end
        fege(-62 * seite, 62 * seite, T[2])
        if zwei then tween(T[3], function(k) hoch = 2.4 * math.sin(k * math.pi) end); hoch = 0; fege(62 * seite, -62 * seite, T[4]) end
        tween(0.5, function(k) hoch = 7 * k end); self.lauf = nil; self:kreist()
    end)
    return dauer
end
-- Feuerstrahl vom Rand her, dreht sich langsam über die Arena. Hinter dem Strahl und dicht am Drachen ist es sicher
function D:atem(b, act)
    local d = self.d; if not d then return 0 end
    if self.lauf then stop(self.lauf) end
    local h, m = b.h.e, kern.mitte; local w = yaw_to(m, h.pos) + 180 + rand(-30, 30); local seite = if rand() < 0.5 then 1 else -1
    local r = dir_of(w); local q = dir_of(w + 90); local fuss = m + r * 17.5; local arm = -58 * seite; local vor, lang = 2.6, 3.3
    d.nachschub = nil
    d:halte(function(_, t)
        local k = m + r * 25 + UP * (6.6 + 0.4 * math.sin(t * 1.7)); local s = -arm * 0.05
        return flug.haltung({ k, k + r * 5 + UP * 2.6 + q * s, k + r * 9 + UP * 6.5 + q * s * 1.6, m + r * 33 + UP * 18 + q * 5, m + r * 27 + UP * 25 + q * 14, m + r * 14 + UP * 27 + q * 21, m + UP * 26 + q * 25 }, 41.6, 38)
    end, { weich = 2.4 })
    d.blick = fuss + dir_of(w + 180 + arm) * 14
    self.lauf = go(function()
        wait(0.5); beiseite(b, w, -seite); W.klang("drache_atem", fuss, { range = 120 })
        local t = 0.5
        while t < vor do
            local dt = time.dt; t += dt; local a = dir_of(w + 180 + arm); d.blick = fuss + a * 14; local k, kr = d:kopf(); d.maul = 0.25 + 0.4 * smooth((t - 1.2) / 1)
            for _ = 1, 3 do local x = dir_of(rand(0, 360)) * 3 + UP * rand(-2, 2); fx:burst{ kind = "glut", pos = k + kr * 2 + x, count = 1, vel = x * -2.2, spread = 0.2, size = 0.03, life = 0.45, drag = 0, color = { 1.6, 8, 5, 1 } } end
            -- Die Linie, auf der es gleich brennt, glimmt vor
            if t > 1.0 then for _ = 1, 5 do local p = fuss + a * rand(1, 34); if mag(flat(p)) < 19 then fx:burst{ kind = "glut", pos = p + UP * 0.05, count = 1, vel = UP * 0.9, spread = 0.2, size = 0.018, life = 0.7, color = { 1.6, 8, 5, 1 } } end end end
            wait(0)
        end
        W.klang("jadefeuer_stoss", fuss, { range = 120 }); W.beben(0.8); d.maul = 1; audio:loop("drachenfeuer", "drache_feuer", 0.9, 0.2, { pos = fuss, range = 90 }); kern.merke("atem", "schlag")
        t = 0; local pause, spur = 0, 0
        kern.gefahr(lang, function(x, v) local d = flat(x - fuss); local k = lerp(-58, 58, smooth((t + v) / lang)) * seite; return vector.dot(d, dir_of(w + 180 + k)) > 0 and math.abs(vector.dot(d, dir_of(w + 270 + k))) < 1.25 end)
        while t < lang do
            local dt = time.dt; t += dt; pause -= dt; arm = lerp(-58, 58, smooth(t / lang)) * seite; local a = dir_of(w + 180 + arm); d.blick = fuss + a * 14
            local k, kr = d:kopf(); local z = fuss + a * 1.5; local mund = k + kr * 2.2; local ab = norm(z - mund)
            for _ = 1, 9 do fx:burst{ kind = "flamme", pos = lerp(mund, z, rand(0, 0.8)), count = 1, area = v3(0.2, 0.2, 0.2), vel = ab * 20, spread = 1.1, size = 0.55, grow = 1.3, life = 0.26, drag = 0.4, color = W.jade } end
            local weit = 0; for x = 1, 34 do if mag(flat(fuss + a * x)) < 19 then weit = x end end; weit *= clamp(t / 0.3, 0.1, 1)
            for _ = 1, 26 do fx:burst{ kind = "flamme", pos = fuss + a * rand(0.5, weit) + UP * 0.15, count = 1, area = v3(0.35, 0.05, 0.35), vel = a * 11 + UP * 2.4, spread = 1.1, size = 0.7, grow = 1.0, life = 0.42, drag = 1, color = W.jade } end
            spur -= dt; if spur < 0 then spur = 0.13; W.licht(fuss + a * rand(3, math.max(weit, 4)) + UP * 0.9, { 0.3, 1, 0.65 }, 120, 0.35, 18); W.glut(fuss + a * rand(1, math.max(weit, 2)), 6, 3) end
            W.beben(0.10)
            local x = flat(h.pos - fuss); local l = vector.dot(x, a); local s = vector.dot(x, dir_of(w + 180 + arm + 90))
            if pause <= 0 and l > 0.6 and l < weit and math.abs(s) < 0.85 and b.h.f:hoehe() < 1.6 then pause = 0.45; kern.treffen(b.h.f, b.f, act, h.pos + UP * 0.9, a) end
            wait(0)
        end
        audio:loop("drachenfeuer", "drache_feuer", 0, 0.5); d.maul = 0; wait(0.4); self.lauf = nil; self:kreist()
    end)
    return vor + lang
end
return M
