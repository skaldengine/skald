-- Orun. Wählt nach Abstand, Winkel und Gewohnheiten des Spielers, wechselt zwischen Druck, Lauern und Ködern.
--   local orun = require("orun"); local b = orun.neu(world:find("orun"), h, drache)      h = Held aus held.luau, drache = Adapter oder nil
--   b:warten()  kniet      b:kaempfen(stufe)  beginnt      b:lenken(dt)  jeden Schritt      b:ruhe()  hört auf
-- Meldet: orun_wende, orun_faellt { b, stufe }, orun_bricht, orun_nova. Zahlen in werte/orun.toml.
local kern, W = require("kern"), require("wirkung")
local WERTE = data("werte/orun")
local ANG, GANG, RHY = WERTE.angriff, WERTE.gang, WERTE.rhythmus
local B = {}; B.__index = B
local M = { WERTE = WERTE }
local mag, norm = vector.magnitude, vector.normalize
local JADE, JADEHELL = { 0.9, 5.0, 2.9, 0.85 }, { 2.2, 9, 5.6, 1 }
local BLITZ = { 1.3, 4, 3.1, 1 }     -- dunkler als er aussieht: jeder Blitz leuchtet mit dem Neunfachen seiner hellsten Farbe
local function von(t) return rand(t[1], t[2]) end
local function boden(p) return v3(p.x, world:ground(p.x, p.z), p.z) end
-- Ein Angriff ohne Klinge, mit den Zahlen aus der Tabelle
local function tat(name, o) local a = ANG[name]; local t = { name = name, schaden = a.schaden, haltung = a.haltung, art = a.art }; for k, v in o or {} do t[k] = v end return t end

function M.neu(e, h, drache)
    local f = kern.neu(e, { leben = WERTE.leben, haltung = WERTE.haltung, team = "orun" })
    local b = setmetatable({ e = e, f = f, h = h, drache = drache, stufe = 1, zustand = "wartet", anzeigename = WERTE.name, flag = {}, zuletzt = {}, neben_ = {}, sachen = {}, drehrate = 0, tempo = 1, verzug_t = 0, uhr = 0, nah_t = 0, feuer = 0, feuer_t = 0, weite = 0, waffe = world:find(e.name .. "_waffe"), gang = nil, brennt = false, heil_t = 9 }, B)
    f.b = b
    f.zeichen = function(_, n, w) b:zeichen(n, w) end
    f.fertig = function(_, c) if c == b.clip then b.flag.ende = true end end
    f.abwehr = function(_, act) if f.unverwundbar > 0 or b.zustand == "szene" or b.zustand == "wartet" then return "daneben" end return "durch" end
    b.lampe = world:spawn{ name = "klingenlicht", pos = { 0, -5, 0 }, light = { pos = { 0, 0, 0 }, color = { 0.28, 1, 0.62 }, power = 0, range = 15, radius = 0.35, flicker = 0.25 } }
    on("treffer", function(ev) if ev.f == f then b:getroffen(ev) elseif ev.f == h.f and ev.von == f then b:traf(ev) end end)
    on("parade", function(ev) if ev.von == f then b:pariert(ev) end end)
    on("haltung_bricht", function(ev) if ev.f == f then b:brechen() end end)
    on("gefallen", function(ev) if ev.f == f then b:fallen() end end)
    on("gegriffen", function(ev) if ev.von == f then b.hat = true end end)
    on("vollstreckung", function(ev) if ev.ziel == f then b:opfern() end end)
    on("zeichen:stich", function(ev) if ev.f == h.f then b:vollstreckt("stich") end end)
    on("zeichen:schnitt", function(ev) if ev.f == h.f then b:vollstreckt("schnitt") end end)
    on("step", function(ev) if ev.who == e then b:schritt(ev) end end)
    M.b = b
    return b
end

-- ---------------------------------------------------------------- Grundlagen
function B:abstand() return dist(self.e.pos, self.h.e.pos) end
function B:winkel() return wrap(yaw_to(self.e.pos, self.h.e.pos) - self.e.yaw) end
function B:vorn(d) return self.e.pos + dir_of(self.e.yaw) * d end
-- Läuft neben der Hauptsache her und endet mit ihr, wenn Orun fällt oder die Gestalt wechselt
function B:neben(f) local g; g = go(function() f(); if g then self.neben_[g] = nil end end); self.neben_[g] = true; return g end
function B:raeumen()
    for g in self.neben_ do stop(g) end; self.neben_ = {}
    for _, e in self.sachen do if e.alive then e:remove() end end; self.sachen = {}
    self:waffe_da(); self.weite = 0
end
function B:merken(e) table.insert(self.sachen, e); return e end
function B:waffe_da() if self.waffe then self.waffe.visible = true end; self.ohne = false end
-- Ganze Maske und Robe, oder zerbrochen und offen
function B:gestalt(zorn) local m = if zorn then "orun_zorn" else "orun"; if self.e.model ~= m then self.e.model = m end; self.e.glow = if zorn then 1.4 else 1 end
function B:halt() if self.lauf then stop(self.lauf); self.lauf = nil end; self.f:stumpf(); W.spur_aus(self.e); self.gang = nil; self.schneidet = false; self.krallt = false; self.e.vel = v3(); self.flug, self.dash, self.wirbelt = nil, nil, nil; self.drehrate = 0; self.e.root_scale = 1; self.e.visible, self.e.hurtable, self.e.solid = true, true, true; if self.waffe and not self.ohne then self.waffe.visible = true end; if self.hat then self.hat = false; self:loslassen() end end
function B:clip_an(name, o)
    o = o or {}
    self.flag, self.clip, self.verzug_t, self.krallt = {}, name, 0, false
    self.e:play(name, { fade = o.fade or 0.16, speed = (o.tempo or 1) * self.tempo, hold = o.hold, start = o.start or 0 })
    self.clip_tempo = (o.tempo or 1) * self.tempo
end
-- Wartet auf ein Zeichen des laufenden Clips
function B:bis(n, max) wait_for(function() return self.flag[n] or self.flag.ende end, max or 9); return self.flag[n] == true end
function B:grund() self.e:base(if self.stufe >= 4 then "z_muede" elseif self.stufe == 3 then "z_stand" elseif self.stolz then "wacht" else "lauern") end

-- ---------------------------------------------------------------- Zeichen aus den Clips
local TUN = {}
function B:zeichen(n, wert)
    self.flag[n] = true
    local e, a = self.e, self.act
    if n == "drehen_aus" then self.drehrate = 0; self.zielt = false
    elseif n == "zoegern" and a and self.verzug then self.verzug = false; self.verzug_t = von(RHY[self.stufe].verzug_dauer); e.clip_speed = 0.16
    elseif n == "an" and a then
        self.f:scharf(a); self.schneidet, self.f.schaft_w = not a.knochen, nil
        W.spur(e, if self.brennt then JADE else { 1.0, 1.15, 1.2, 0.42 }, if self.brennt then 0.34 else 0.22, 0.52)
        W.klang("glefe_schwung", e.pos, { pitch = if a.art == "schwer" then 1 else 0.86, range = 60 }); if rand() < 0.55 then W.klang("orun_laut", e.pos, { range = 60 }) end
    elseif n == "aus" then W.spur_aus(e); self.schneidet = false
    elseif n == "knie" then W.klang("orun_schritt", e.pos, { pitch = 0.8 }); W.staub(self:vorn(0.8), 16, 0.34, 2.4); W.beben(0.6, e.pos) end
    local t = self.clip and TUN[self.clip]
    if t and t[n] then t[n](self, a, wert) end
end
function B:schritt(ev)
    if self.zustand == "wartet" then return end
    W.klang("orun_schritt", ev.pos, { vol = 0.5 + 0.4 * clamp(ev.force or 1, 0, 1), range = 55 }); W.staub(ev.pos, 5, 0.2, 1); W.beben(0.13, ev.pos)
end
-- Spitze der Klinge am Boden
function B:spitze() local _, s = self.e:blade(); return boden(s) end

-- ---------------------------------------------------------------- Was die einzelnen Angriffe über die Klinge hinaus tun
local function bogenwurf(b) if b.stufe == 2 and (b:abstand() > 3.6 or rand() < 0.35) then b:neben(function() wait(0.10); b:bogen() end) end end
TUN.sense1 = { an = bogenwurf }
TUN.sense3 = { an = bogenwurf }
TUN.spalter = { aufschlag = function(b) local p = b:spitze(); W.einschlag(p, 1.15, b.brennt); W.klang("glefe_schlag", p, { range = 80 }); if b.stufe == 2 then for _, w in { -24, 0, 24 } do b:neben(function() b:riss(p, b.e.yaw + w) end) end end end }
TUN.stiel = { nah = function(b, a) W.klang("glefe_schwung", b.e.pos, { pitch = 1.2 }); kern.merke("stiel", "schlag"); if kern.flaeche(b.f, { ort = b:vorn(1.55), radius = 1.35, act = a, hoehe = 1.6 }) then W.beben(0.3) end end }
TUN.kehre = { dreh = function(b) b.drehrate = 620; b.zielt = true end, dreh_aus = function(b) b.drehrate = 0 end }
TUN.sprung = {
    ab = function(b)
        local e = b.e; local d = 1.10 / b.clip_tempo
        -- Er springt dorthin, wo der Held gleich ist, aber nie weiter als 14 m
        local z = b.h.e.pos + flat(b.h.e.vel) * 0.45; local r = flat(z - e.pos); local l = mag(r); r = if l > 0.1 then r / l else dir_of(e.yaw)
        b.flug = { a = e.pos, z = e.pos + r * clamp(l - ANG.sprung.ziel, 0.5, 14), t = 0, d = d }
        e.jump = 19 * d / 2; e.solid = false; b.weite = 4.5
        W.staub(e.pos, 26, 0.4, 3.4); W.steine(e.pos, 12, 4); W.beben(0.6, e.pos); W.klang("orun_laut", e.pos, { range = 80 })
        W.warnkreis(boden(b:vorn(0) + (b.flug.z - b.flug.a) + r * 1.8), 2.3, d + 0.02)
    end,
    aufschlag = function(b)
        b.flug = nil; b.e.solid = true; b.weite = 0
        local p = b:spitze(); W.einschlag(p, 1.6, b.brennt); W.klang("glefe_schlag", p, { pitch = 0.85, range = 90 }); W.halt(0.05)
        local r = ANG.sprung.ring
        W.ring(p, r[1], r[2], r[3], if b.brennt then JADEHELL else { 0.75, 0.8, 0.78, 0.34 }, 1.0)
        b:neben(function() b:druckring(p, r[1], r[2], r[3], tat("sprung", { name = "sprungring", schaden = r[4], art = "umwerfen" })) end)
    end,
}
TUN.ansturm = { los = function(b) W.staub(b.e.pos, 24, 0.36, 3.4); W.beben(0.4, b.e.pos); W.klang("orun_laut", b.e.pos, { pitch = 1.1, range = 80 }) end }
TUN.wirbel = { schwung = function(b, a) b.runde = (b.runde or 0) + 1; b.f:stumpf(); a.hat = false; b.f:scharf(a); W.klang("glefe_schwung", b.e.pos, { pitch = 1.15, range = 60 }); W.staub(b.e.pos, 6, 0.3, 3) end }
TUN.wirbel_aus = { aufschlag = function(b) local p = b:spitze(); W.einschlag(p, 1.3, true); W.klang("glefe_schlag", p, { range = 80 }); kern.flaeche(b.f, { ort = p, radius = 2.4, act = tat("wirbel", { name = "wirbelschlag", schaden = ANG.wirbel.ende, art = "umwerfen" }), hoehe = 0.6 }) end }
TUN.blitzruf = {
    laden = function(b) b:laden(0.65) end,
    blitz = function(b) local s = b:spitze_oben(); fx:bolt{ from = s + v3(rand(-2, 2), 30, rand(-2, 2)), to = s, color = { 8, 16, 13, 1 }, width = 0.12, life = 0.4, jag = 1 }; W.licht(s, { 0.55, 1, 0.88 }, 240, 0.35, 30); W.klang("blitz", s, { range = 100 }); W.beben(0.7, s); b:neben(function() b:blitzruf() end) end,
}
TUN.pflanzen = {
    laden = function(b) b:laden(0.45) end,
    aufschlag = function(b) local p = b:spitze(); W.einschlag(p, 1.5, true); W.klang("glefe_schlag", p, { pitch = 0.8, range = 90 }) end,
    welle = function(b) b:neben(function() for i = 1, ANG.pflanzen.wellen do b:neben(function() b:welle(ANG.pflanzen.dauer) end); wait(1.25) end end) end,
}
TUN.entflammen = {
    schmerz = function(b) W.klang("orun_schmerz", b.e.pos, { range = 90 }) end,
    zuenden = function(b) W.klang("jadefeuer_stoss", b.e.pos, { range = 90 }); b:laden(0.5) end,
    brennt = function(b) b.brennt = true; b.feuer = 1; local a, s = b.e:blade(); for i = 0, 6 do W.flamme(lerp(a, s, i / 6), 9, 0.6, v3(0.12, 0.12, 0.12), 1.3) end; W.licht(s, { 0.3, 1, 0.65 }, 300, 0.8, 30); W.blitzweiss = 0.35; W.beben(0.8, b.e.pos) end,
    schrei = function(b)
        W.klang("orun_bruellen", b.e.pos, { range = 120 }); W.beben(1.2, b.e.pos); W.ring(boden(b.e.pos), 1, 12, 0.7, JADEHELL, 1.4); W.glut(b.e.pos + UP * 2, 80, 6)
        -- Der Schrei schiebt den Helden fort, schadet aber nicht
        local d = b:abstand(); if d < 8 and b.h.e.grounded then b:neben(function() local r = norm(flat(b.h.e.pos - b.e.pos) + v3(0, 0, 0.01)); local t = 0; while t < 0.4 do t += time.dt; b.h.e.pos += r * (9 * (1 - t / 0.4) * time.dt); wait(0) end end) end
    end,
}
local function funkeln(b) local a, s = b.e:blade(); W.knistern(a, s, 1.4); W.knistern(s, s + v3(rand(-1, 1), rand(-1, 1), rand(-1, 1)), 1) end
TUN.z_hieb1 = { an = funkeln }
TUN.z_hieb2 = { an = funkeln }
TUN.z_kralle = { kralle = function(b, a) b.f:scharf(a); b.krallt = true; W.klang("glefe_schwung", b.e.pos, { pitch = 1.3 }) end, aus = function(b) b.krallt = false end }
TUN.z_griff = { greifen = function(b, a) b.f:scharf(a); b.krallt = true; W.klang("orun_laut", b.e.pos, { pitch = 0.9, range = 70 }) end, aus = function(b) b.krallt = false end }
TUN.z_griff_halten = {
    blitz = function(b) local p = b.e:bone("hand_l"); if b.hat then W.blitz(boden(p), 0.45); b:entladung(0.55) end end,
    werfen = function(b) if b.hat then b.hat = false; b:loslassen(true) end end,
}
TUN.z_dash = {
    weg_rauch = function(b)
        local e = b.e
        W.rauch(e.pos + UP * 2.2, 46); W.klang("jadefeuer_stoss", e.pos, { pitch = 1.2, range = 80 }); e.visible, e.hurtable, e.solid = false, false, false; if b.waffe then b.waffe.visible = false end
        b.dash = { t = 0, d = rand(0.42, 0.75), von = e.pos }; e.clip_speed = 0
    end,
    aufschlag = function(b) local p = b:spitze(); W.einschlag(p, 1.05, true); W.klang("glefe_schlag", p, { pitch = 1.1, range = 80 }); kern.flaeche(b.f, { ort = p, radius = 1.5, act = b.act, hoehe = 0.5 }) end,
}
TUN.z_wurf = { wurf = function(b) b:neben(function() b:werfen() end) end }
TUN.z_rueckruf = { ruf = function(b) if b.glefe then b:neben(function() b:rueckruf() end) end end, fang = function(b) b:waffe_da(); local a, s = b.e:blade(); W.licht(s, { 0.4, 1, 0.75 }, 160, 0.3, 14); W.klang("ruestung", b.e.pos) end }
TUN.z_schrei = { schrei = function(b) W.klang("orun_bruellen", b.e.pos, { range = 120 }); W.beben(0.9, b.e.pos); W.ring(boden(b.e.pos), 1, 8, 0.6, JADEHELL, 1); W.glut(b.e.pos + UP * 2.5, 50, 6) end }
TUN.z_nova = {
    sammeln = function(b) b:neben(function() b:nova() end) end,
    aufschlag = function(b) b.nova_jetzt = true end,
}
function B:spitze_oben() local _, s = self.e:blade(); return s end
-- Kraft sammelt sich in der Klinge
function B:laden(d)
    W.klang("blitz_ladung", self.e.pos, { range = 70 })
    self:neben(function() local t = 0; while t < d do t += wait(0.06); local a, s = self.e:blade(); W.knistern(lerp(a, s, rand()), s + v3(rand(-1.4, 1.4), rand(-1, 1.4), rand(-1.4, 1.4)), 1.2); fx:burst{ kind = "glut", pos = s, count = 4, area = v3(1.2, 1.2, 1.2), vel = v3(), spread = 0.4, size = 0.013, life = 0.5, color = { 1.4, 7, 4, 1 } }; W.licht(s, { 0.35, 1, 0.7 }, 60, 0.12, 12) end end)
end

-- ---------------------------------------------------------------- Feuer und Blitz über den Boden
-- Fliegender Feuerbogen: quer zur Flugrichtung 3,4 m breit, hüfthoch. Durchrollen oder zur Seite
function B:bogen()
    local a = ANG.bogen; local p = self:vorn(1.6) + UP * 0.95; local y = yaw_to(p, self.h.e.pos + flat(self.h.e.vel) * 0.18)
    local r, q = dir_of(y), dir_of(y + 90); local act, s, hat = tat("bogen"), 0, false
    kern.gefahr(a.weite / a.tempo, function(x, v) local d = flat(x - p); return math.abs(vector.dot(d, q)) < 1.8 and math.abs(vector.dot(d, r) - s - a.tempo * v) < 0.7 end)
    kern.merke("bogen", "schlag"); W.klang("jadefeuer_stoss", p, { vol = 0.8, range = 60 })
    local bild = self:merken(world:spawn{ name = "feuerbogen", model = "feuerbogen", pos = p, rot = { y, 0, 0 }, scale = 0.4, glow = 1, rt = false, snow = 0 })
    while s < a.weite and bild.alive do
        local dt = time.dt; s += a.tempo * dt; local m = p + r * s
        if mag(flat(m)) > 20 then break end
        local k = 1 - 0.5 * smooth(s / a.weite)
        bild.pos = m; bild.scale = clamp(0.4 + s * 0.4, 0, 1); bild:rotate(y, 0, 5 * math.sin(s * 1.7)); bild.glow = k * rand(0.22, 0.36); bild.dissolve = clamp((s / a.weite - 0.8) / 0.2, 0, 1)
        for i = -4, 4 do
            local u = i / 4; local x = m + q * (u * 1.75) - r * (u * u * 0.75) + UP * (u * 0.22)
            if rand() < 0.8 then fx:burst{ kind = "flamme", pos = x, count = 1, area = v3(0.1, 0.1, 0.1), vel = r * 5 + UP * 0.6, spread = 0.5, size = 0.34, grow = 0.5, life = 0.34, color = W.jade } end
        end
        if math.floor(s / 2.4) ~= math.floor((s - a.tempo * dt) / 2.4) then W.licht(m, { 0.3, 1, 0.65 }, 46, 0.3, 10) end
        if not hat then
            local d = flat(self.h.e.pos - m)
            if math.abs(vector.dot(d, q)) < 1.75 and math.abs(vector.dot(d, r) + 0.2) < 0.55 and self.h.f:hoehe() < 1.15 then hat = true; kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP, r) end
        end
        wait(0)
    end
    if bild.alive then bild:remove() end
end
-- Der Boden reißt auf, Feuer schießt heraus
function B:riss(p, yaw)
    local a = ANG.riss; local r, q = dir_of(yaw), dir_of(yaw + 90); local act, s, n, hat = tat("riss"), 0.4, 0, false
    kern.gefahr(a.weite / a.tempo, function(x, v) local d = flat(x - p); local l = vector.dot(d, r); return math.abs(vector.dot(d, q)) < 0.8 and l > s - 1 and l < s + a.tempo * v + 0.5 end)
    kern.merke("riss", "schlag"); W.klang("jadefeuer_stoss", p, { range = 60 })
    while s < a.weite do
        local dt = time.dt; s += a.tempo * dt
        while n * 0.95 < s do
            local x = p + r * (n * 0.95); if mag(flat(x)) > 18.5 then s = 99; break end
            W.zeichen("spalt", x, yaw, 1.05, 3.4, { glut = 6, wachs = 0.05 }); W.flamme(x + r * 0.5, 9, 0.62, v3(0.18, 0.05, 0.3), 3.6); W.steine(x, 3, 4)
            if n % 3 == 0 then W.licht(x + UP * 0.7, { 0.3, 1, 0.65 }, 70, 0.7, 11); W.beben(0.16, x) end
            n += 1
        end
        if not hat then
            local d = flat(self.h.e.pos - p); local l = vector.dot(d, r)
            if l > s - 2.2 and l < s + 0.5 and l > 0.2 and math.abs(vector.dot(d, q)) < 0.75 and self.h.f:hoehe() < 0.7 then hat = true; kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP * 0.8, norm(q * vector.dot(d, q) + r * 0.6 + v3(0, 0, 0.001))) end
        end
        wait(0)
    end
end
-- Welle am Boden: springen oder durchrollen
function B:druckring(p, a, z, dauer, act)
    local t, hat = 0, false; kern.merke(act.name, "schlag")
    kern.gefahr(dauer, function(x, v) return math.abs(dist(x, p) - W.ring_radius(a, z, (t + v) / dauer)) < 0.8 end)
    while t < dauer do
        t += wait(0); local r = W.ring_radius(a, z, t / dauer); local d = flat(self.h.e.pos - p); local l = mag(d)
        if not hat and math.abs(l - r) < 0.55 and self.h.f:hoehe() < 0.35 then hat = true; kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP * 0.5, if l > 0.1 then d / l else v3(0, 0, 1)) end
    end
end
-- Feuer läuft vom Rand zur Mitte
function B:welle(dauer)
    local act, t, hat, m = tat("pflanzen", { name = "welle" }), 0, false, kern.mitte
    kern.gefahr(dauer, function(x, v) return math.abs(dist(x, m) - W.ring_radius(17, 1.6, (t + v) / dauer)) < 0.65 end)
    kern.merke("welle", "schlag"); W.klang("welle", m, { range = 120 }); W.ring(m, 17, 1.6, dauer, JADEHELL, 1.1)
    while t < dauer do
        local dt = time.dt; t += dt; local r = W.ring_radius(17, 1.6, t / dauer); local n = 10 + r * 1.5
        for _ = 1, math.floor(n) do local w = rand(0, 360); fx:burst{ kind = "flamme", pos = m + dir_of(w) * (r + rand(0, 0.5)) + UP * 0.08, count = 1, vel = UP * 1.9 - dir_of(w) * 1.6, spread = 0.4, size = 0.62, grow = 0.6, life = 0.55, color = W.jade } end
        local d = flat(self.h.e.pos - m); local l = mag(d)
        if not hat and math.abs(l - r) < 0.5 and self.h.f:hoehe() < 0.45 then hat = true; kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP * 0.5, if l > 0.1 then -d / l else v3(0, 0, 1)) end
        wait(0)
    end
    W.flamme(m, 60, 0.9, v3(1.4, 0.1, 1.4), 5); W.licht(m + UP, { 0.3, 1, 0.65 }, 220, 0.5, 20)
end
-- Zeichen am Boden, dann schlägt der Blitz ein. Er zielt abwechselnd auf den Helden und vor ihn
function B:blitzruf()
    local a = ANG.blitzruf; local n = a.zahl + (if self.stufe >= 3 then 1 else 0)
    for i = 1, n do
        local h = self.h.e; local p = h.pos + (if i % 2 == 0 then flat(h.vel) * 0.62 else v3()) + (if i == n then v3() else dir_of(rand(0, 360)) * rand(0, 0.8))
        if mag(flat(p)) > 17 then p = norm(flat(p)) * 17 end
        p = boden(p); W.warnkreis(p, a.radius, a.warnung); W.klang("blitz_ladung", p, { vol = 0.6 }); kern.merke("blitzruf", "schlag")
        kern.gefahr(a.warnung, function(x, v) return dist(x, p) < a.radius + 0.4 end, function(x) return x - p end)
        self:neben(function() wait(a.warnung); W.blitz(p, 1); kern.flaeche(self.f, { ort = p, radius = a.radius, act = tat("blitzruf"), hoehe = 3 }) end)
        wait(a.abstand)
    end
end

-- ---------------------------------------------------------------- Glefe werfen und rufen
local function legen(e, p, r) local h = mag(flat(r)); e.pos = p; e:rotate(yaw_to(v3(), r) - 90 + 180, 0, math.deg(math.atan2(-r.y, h)) * -1) end
function B:werfen()
    local s = self.e:bone("hand_r"); local a = ANG.z_wurf
    self.ohne = true; self.waffe.visible = false
    local g = self:merken(world:spawn{ name = "wurfglefe", model = "glefe", pos = s, scale = self.e.scale, glow = 1 }); self.glefe = g
    local ziel = boden(self.h.e.pos + flat(self.h.e.vel) * 0.22) + UP * 0.35; local r = norm(ziel - s); local act = tat("z_wurf"); local hat = false
    kern.merke("z_wurf", "schlag"); W.klang("glefe_schwung", s, { pitch = 0.7, range = 90 }); W.licht(s, { 0.4, 1, 0.8 }, 200, 0.3, 16)
    local p, alt = s, s
    kern.gefahr(1.2, function(x, v) local d = flat(x - p); return math.abs(vector.dot(d, norm(flat(dir_of(yaw_to(v3(), r) + 90))))) < 0.8 and vector.dot(d, norm(flat(r))) > -1 and vector.dot(d, norm(flat(r))) < a.tempo * v + 1 end)
    while p.y > 0.25 and mag(flat(p)) < 18.6 do
        if not g.alive then return end
        local dt = time.dt; alt = p; p += r * (a.tempo * dt); legen(g, p, r)
        fx:bolt{ from = alt - r * 1.5, to = p + r * 2.6, color = BLITZ, width = 0.05, life = 0.12, jag = 0.35 }
        fx:burst{ kind = "glut", pos = p, count = 5, area = v3(0.2, 0.2, 0.2), vel = v3(), spread = 1, size = 0.014, life = 0.6, color = { 1.4, 7, 4, 1 } }
        if not hat then
            local k = self.h.e.pos + UP * 0.95; local u = clamp(vector.dot(k - alt, r), 0, mag(p - alt) + 2.4); local x = alt + r * u
            if mag(flat(k - x)) < 0.55 and math.abs(k.y - x.y) < 1.1 then hat = true; kern.treffen(self.h.f, self.f, act, x, r) end
        end
        wait(0)
    end
    if not g.alive then return end
    p = v3(p.x, 0.9, p.z); legen(g, p, norm(r * 0.6 - UP)); self.steckt = p
    W.blitz(boden(p), 1); W.warnkreis(boden(p), 2.4, 0.42, { 0.9, 4.2, 2.6, 0.4 })
    -- Der Stab leitet noch einmal nach
    kern.gefahr(0.45, function(x) return dist(x, p) < 2.7 end, function(x) return x - p end)
    wait(0.42)
    kern.flaeche(self.f, { ort = boden(p), radius = 2.4, act = tat("z_wurf", { name = "nachschlag", schaden = 14, art = "leicht" }), hoehe = 1.2 }); for _ = 1, 5 do local w = dir_of(rand(0, 360)) * rand(1, 2.3); W.knistern(p + UP, boden(p + w), 2) end
end
function B:rueckruf()
    local g = self.glefe; if not g or not g.alive then self:waffe_da(); return end
    local p, t, d, hat = self.steckt or g.pos, 0, 0.56, false; local act = tat("z_wurf", { name = "rueckruf", schaden = ANG.z_wurf.rueckweg, art = "schwer" })
    kern.merke("rueckruf", "schlag"); W.klang("glefe_schwung", p, { pitch = 1.3, range = 90 }); W.funken(p, UP, 30, BLITZ); W.steine(boden(p), 8, 4)
    local a = p
    kern.gefahr(d, function(x, v) local q = clamp((t + v) / d, 0, 1) ^ 1.6; return mag(flat(lerp(a, self.e:bone("hand_r"), q) - x)) < 1.3 end)
    while t < d and g.alive do
        t += time.dt; local q = clamp(t / d, 0, 1) ^ 1.6; local z = self.e:bone("hand_r"); local x = lerp(a, z, q) + UP * (math.sin(q * math.pi) * 0.35); local r = norm(x - p + v3(0, 0, 1e-4))
        legen(g, x, r); fx:bolt{ from = p, to = x + r * 0.4, color = BLITZ, width = 0.04, life = 0.14, jag = 0.3 }
        local k = self.h.e.pos + UP * 1.0; local u = clamp(vector.dot(k - p, r), -1, mag(x - p) + 1); local c = p + r * u
        if not hat and mag(flat(k - c)) < 0.6 and math.abs(k.y - c.y) < 1.1 then hat = true; kern.treffen(self.h.f, self.f, act, c, r) end
        p = x; wait(0)
    end
    if g.alive then g:remove() end; self.glefe = nil
end

-- ---------------------------------------------------------------- Griff
function B:halten_griff()
    local h = self.h; h:setze("gegriffen", "gegriffen", { fade = 0.08, hold = true }); h.f.unverwundbar = 0; h.e.solid = false; h.haelt = false
    W.klang("held_schmerz", h.e.pos); W.halt(0.09); W.beben(0.6); self.weite = 0.6
    self:clip_an("z_griff_halten", { fade = 0.12 })
    while self.hat do
        local p = self.e:bone("hand_l"); h.e.pos = v3(p.x, p.y - 1.42, p.z); h.e.yaw = yaw_to(p, self.e.pos); h.e.vel, h.e.jump = v3(), 0
        if rand() < time.dt * 14 then W.knistern(p, h.e.pos + UP * rand(0.3, 1.5), 0.7) end; wait(0)
    end
    self.weite = 0; self:bis("frei")
end
-- Blitz durch den Gegriffenen: Teil des Schadens, der Rest kommt beim Aufprall
function B:entladung(k) local h = self.h; h.f.unverwundbar = 0; local a = tat("z_griff", { name = "griff_blitz", art = "leicht" }); a.schaden *= k; kern.treffen(h.f, self.f, a, h.e.pos + UP, dir_of(self.e.yaw)); if h.f:tot() then self.hat = false; h.e.solid = true end end
function B:loslassen(wurf)
    local h = self.h; h.e.solid = true; if h.f:tot() then return end
    h.zustand = "gegriffen_offen"
    if wurf then h.f.unverwundbar = 0; local a = tat("z_griff", { name = "griff_wurf", art = "schleudern", wurf = 10 }); a.schaden *= 0.45; h.e.yaw = self.e.yaw + 180; kern.treffen(h.f, self.f, a, h.e.pos + UP, dir_of(self.e.yaw)) else h.f.unverwundbar = 0.6; h:loese(0.2) end
end

-- ---------------------------------------------------------------- Letztes Aufbäumen
-- Drei goldene Bannkreise leuchten auf. Wer in einem steht, übersteht den Schlag
function B:nova()
    emit("orun_nova", { b = self }); self.nova_jetzt = false; self.weite = 5
    local kreise, w0, m = {}, rand(0, 360), kern.mitte
    -- Einer liegt immer in Reichweite
    local w1 = if mag(flat(self.h.e.pos)) > 1 then yaw_to(m, self.h.e.pos) + rand(-35, 35) else w0
    for i = 0, 2 do
        local p = boden(m + dir_of(w1 + i * 120) * (8.5 + i % 2)); local z = W.zeichen("runen", p, rand(0, 360), 2.4, 99, { glut = 1.6, wachs = 0.5, halt = true, farbe = "bannrunen" }); table.insert(kreise, { p = p, z = z }); W.ring(p, 0.2, 2.6, 0.5, { 5, 3.6, 1.5, 0.9 }, 0.5)
        table.insert(self.sachen, z.e)
        local l = world:spawn{ name = "bann" .. i, pos = p + UP * 1.2, light = { pos = { 0, 0, 0 }, color = { 1, 0.76, 0.4 }, power = 34, range = 9, radius = 0.4 } }; self:merken(l); kreise[i + 1].l = l
    end
    self.kreise = kreise; W.klang("orun_gesang", nil, { vol = 0.7 }); W.warnkreis(m, 17.5, 4.1, { 0.30, 1.9, 1.1, 0.35 })
    local t = 0
    while not self.nova_jetzt and t < 9 do
        local dt = time.dt; t += dt; local z = self.e.pos + UP * 2.6
        for _ = 1, 5 do local d = dir_of(rand(0, 360)); fx:burst{ kind = "glut", pos = z + d * rand(5, 10) + UP * rand(-2, 3), count = 1, vel = -d * 8, spread = 0.4, size = 0.02, life = 0.9, drag = 0, color = { 1.6, 8, 5, 1 } } end
        if rand() < dt * (4 + 6 * t) then local d = dir_of(rand(0, 360)); W.knistern(z, z + d * rand(1.5, 4) + UP * rand(-2, 2), 2.4) end
        for _, k in kreise do if rand() < dt * 26 then fx:burst{ kind = "glut", pos = k.p + dir_of(rand(0, 360)) * 2.3 + UP * 0.05, count = 1, vel = UP * 1.5, spread = 0.1, size = 0.012, life = 1.1, gravity = -0.4, color = { 7, 4.8, 2, 1 } } end end
        W.beben(0.05 + 0.03 * t); self.lampe_plus = 40 * t
        wait(0)
    end
    self.lampe_plus = 0; self.weite = 0
    local sicher = false
    for _, k in kreise do if dist(k.p, self.h.e.pos) < 2.45 then sicher = true; W.ring(k.p, 2.5, 3.2, 0.8, { 7, 5, 2.2, 1 }, 0.4); W.funken(self.h.e.pos + UP * 1.4, UP, 60, { 8, 6, 3, 1 }) end end
    kern.merke("nova", "schlag")
    W.blitzweiss = 1; W.beben(2); W.klang("blitz", nil, { vol = 1 }); W.klang("jadefeuer_stoss", nil, { pitch = 0.7 }); W.ring(boden(self.e.pos), 0.5, 19, 0.8, { 4, 14, 9, 1 }, 2.4); W.einschlag(boden(self.e.pos), 2, true)
    for i = 0, 7 do local d = dir_of(i * 45 + rand(-15, 15)); W.blitz(boden(m + d * rand(5, 16)), 0.7) end
    for i = 1, 60 do local d = dir_of(rand(0, 360)); W.flamme(m + d * rand(1, 17), 2, 0.8, v3(0.4, 0.1, 0.4), 4) end
    if not sicher then self.h.f.unverwundbar = 0; kern.treffen(self.h.f, self.f, tat("nova", { unblockbar = true, wurf = 11 }), self.h.e.pos + UP, norm(flat(self.h.e.pos - self.e.pos) + v3(0, 0, 0.01))) else kern.merke("nova", "daneben") end
    wait(0.8)
    for _, k in kreise do k.z.halt = nil; k.z.t = 0; k.z.d = 1.2; if k.l.alive then k.l:remove() end end
end

-- ---------------------------------------------------------------- Angreifen
-- Ein Schlag. Gibt den Namen des nächsten Glieds zurück, wenn die Kette weitergeht
function B:schlag(name)
    local a, r, h = ANG[name], RHY[self.stufe], self.h
    self.zustand, self.gang, self.e.vel = "angriff", nil, v3()
    self.zuletzt[name] = self.uhr; self.letzter = name
    self.act = { name = name, schaden = a.schaden * r.schaden, haltung = a.haltung, art = a.art, radius = a.radius, knochen = a.knochen, unblockbar = a.art == "griff", einmal = true }
    -- Wer nur rollt, bekommt mehr verzögerte Schläge
    local pv = (a.verzug or r.verzug) + 0.12 * math.min(h:oft("ausweichen", 4), 3)
    self.verzug = rand() < pv
    self.drehrate, self.zielt = (a.drehen or 120), true
    self.weg, self.zielab = a.weg, a.ziel
    self:clip_an(name)
    if name == "wirbel" then return self:wirbeln() end
    if name == "z_dash" then return self:rauchschritt() end
    self:bis("kette")
    if name == "z_griff" and self.hat then self:halten_griff(); return nil end
    if self.flag.ende then return nil end
    return self:folge(a)
end
function B:folge(a)
    if not a.folgt then return nil end
    local d, w, q = self:abstand(), math.abs(self:winkel()), rand()
    if self.h.f:tot() then return nil end
    for n, p in a.folgt do
        local z = ANG[n]
        if n == "kehre" and w < 100 then continue end
        if n ~= "kehre" and n ~= "z_dash" and (w > 100 or d > (z.fern or 7.5)) then continue end
        if q < p then return n end
        q -= p
    end
    -- Steht der Held nach der Kette im Rücken, kehrt er sich um
    if self.stufe <= 2 and w > 120 and d < 4.2 and rand() < 0.35 then return "kehre" end
    return nil
end
function B:kette(name)
    local n, k = name, 0
    while n and k < 6 do n = self:schlag(n); k += 1 end
    self:bis("frei"); self.zustand = "frei"; self.act = nil
end
function B:wirbeln()
    self:clip_an("wirbel_an"); self:bis("los"); self.runde = 0; local n = math.floor(rand(ANG.wirbel.runden[1], ANG.wirbel.runden[2] + 0.99))
    self:clip_an("wirbel", { fade = 0.05 }); self.wirbelt = true; W.spur(self.e, JADE, 0.4, 0.5)
    wait_for(function() return self.runde >= n end, 6)
    self.wirbelt = false; self.f:stumpf(); self:clip_an("wirbel_aus", { fade = 0.06 }); self.drehrate = 60; self:bis("aus"); self.drehrate = 0; self:bis("frei"); return nil
end
function B:rauchschritt()
    self:bis("weg_rauch"); wait(0)
    local d = self.dash; local h, e = self.h.e, self.e
    if d then
        -- Er taucht neben dem Helden wieder auf. Rauch am Boden zeigt die Stelle vorher
        wait(d.d * 0.4)
        -- Seitlich oder vorn im Bild, nie dort, wo die Kamera steht: sonst sieht man ihn nicht kommen
        local blick = yaw_to(cam.pos, h.pos); local y = blick + (if rand() < 0.5 then 1 else -1) * (if rand() < 0.65 then rand(65, 110) else rand(10, 50)); local p = h.pos + flat(h.vel) * 0.25 + dir_of(y) * 3.4
        if mag(flat(p)) > 15.5 then p = norm(flat(p)) * 15.5 end
        p = boden(p); W.warnkreis(p, 1.5, d.d * 0.6); W.rauch(p + UP * 0.6, 18)
        wait(d.d * 0.6)
        e:teleport(p, yaw_to(p, h.pos)); e.visible, e.hurtable, e.solid = true, true, true; if self.waffe then self.waffe.visible = true end
        W.rauch(p + UP * 2.2, 40); W.klang("jadefeuer_stoss", p, { pitch = 0.9, range = 80 }); self.dash = nil
        self.drehrate = 400; self:clip_an("z_dash", { start = 0.62, tempo = 0.72, fade = 0 })
    end
    self:bis("kette")
    if self.flag.ende then return nil end
    return self:folge(ANG.z_dash)
end

-- ---------------------------------------------------------------- Denken
function B:waehle()
    local d, w, h, best, summe = self:abstand(), math.abs(self:winkel()), self.h, {}, 0
    local rollt, heilt = h:oft("ausweichen", 3.5) >= 4, self.heil_t < 0.9
    for n, a in ANG do
        if not a.stufen or not table.find(a.stufen, self.stufe) then continue end
        if d < a.nah or d > a.fern or w > a.winkel or (a.winkel_ab and w < a.winkel_ab) then continue end
        if self.uhr - (self.zuletzt[n] or -99) < a.abkling then continue end
        if (n == "schweif" or n == "atem") and (not self.drache or self.uhr - (self.drache_t or -99) < 16 or self.uhr < 8) then continue end
        local g = a.gewicht
        if n == self.letzter then g *= 0.3 end
        if self.nah_t > 3 and (n == "stiel" or n == "kehre" or n == "z_kralle" or n == "z_dash") then g *= 2 end
        if rollt and (n == "spalter" or n == "blitzruf" or n == "pflanzen" or n == "z_griff" or n == "sense1") then g *= 1.8 end
        if heilt and (n == "stoss" or n == "ansturm" or n == "z_dash" or n == "z_wurf" or n == "z_hieb1" or n == "sprung") then g *= 3.5 end
        -- Was er noch nie gezeigt hat, kommt früher
        if not self.zuletzt[n] then g *= 1.7 end
        summe += g; table.insert(best, { n, g })
    end
    local q = rand() * summe
    for _, x in best do q -= x[2]; if q <= 0 then return x[1] end end
    return nil
end
-- Umkreisen, herankommen oder offen stehen, bis die Pause vorbei ist oder der Held einen Anlass gibt
function B:lauern(s)
    local t, r, h = 0, RHY[self.stufe], self.h
    local koeder = rand() < r.koeder and self:abstand() < 9
    self.stolz = koeder and self.stufe <= 2; self:grund()
    local seite = if rand() < 0.5 then 1 else -1; local art = if koeder then "steht" else "kreist"
    local gesehen = nil
    self.zustand = "frei"
    while t < s do
        t += time.dt
        local d = self:abstand()
        self.gang = { art = if d > 7.5 and art ~= "steht" then "heran" elseif d < 2.6 and self.stufe <= 2 and art ~= "steht" then "weg" else art, seite = seite }
        -- Heilen bestraft er nach einer menschlichen Schrecksekunde
        if self.heil_t < 0.8 and self.heil_t > 0.25 and d < 12 and rand() < 0.10 then break end
        -- Wer in die Pause hinein schlägt, reizt ihn
        if h:oft("hieb", 0.4) > 0 and d < 3.8 then gesehen = (gesehen or 0) + time.dt; if gesehen > (if koeder then 0.35 else 0.95) then break end end
        if koeder and d < 3.4 and t > 0.4 then if rand() < time.dt * 1.6 then break end end
        wait(0)
    end
    self.gang = nil; self.stolz = false; self:grund()
end
function B:heran(max)
    local t = 0; self:grund()
    while t < max and self:abstand() > 4.6 do t += time.dt; self.gang = { art = "eilt" }; wait(0) end
    self.gang = nil
end
function B:denken()
    self.zustand = "frei"
    while true do
        if self.h.f:tot() then self.gang = { art = "ruht" }; self:grund(); wait(0.3); continue end
        if self.stufe == 1 and self.f.leben < self.f.max * WERTE.wende then self:wende() elseif self.stufe == 3 and self.f.leben < self.f.max * WERTE.nova then self:aufbaeumen() end
        local r = RHY[self.stufe]; self.tempo = r.tempo; self.f.verwundbar = r.verwundbar or 1
        local n = math.floor(rand(r.druck[1], r.druck[2] + 0.99))
        for _ = 1, n do
            if self.h.f:tot() then break end
            -- Nicht auf einen Liegenden einschlagen: er tritt zurück und lässt ihn aufstehen
            if self.h.zustand == "boden" or self.h.zustand == "aufstehen" then self:lauern(0.9) end
            local a = self:waehle()
            if not a then
                if math.abs(self:winkel()) > 70 then self.gang = { art = "wendet" }; wait(0.25); self.gang = nil elseif self:abstand() > 5 then self:heran(rand(0.5, 1.1)) else self:lauern(0.35) end
                a = self:waehle()
            end
            if a == "schweif" or a == "atem" then self:mit_drache(a) elseif a == "z_wurf" then self:wurf() elseif a then self:kette(a) end
            if (self.stufe == 1 and self.f.leben < self.f.max * WERTE.wende) or (self.stufe == 3 and self.f.leben < self.f.max * WERTE.nova) then break end
            wait(rand(0.05, 0.25))
        end
        if not ((self.stufe == 1 and self.f.leben < self.f.max * WERTE.wende) or (self.stufe == 3 and self.f.leben < self.f.max * WERTE.nova)) then self:lauern(von(r.pause)) end
    end
end
function B:wurf()
    self:schlag("z_wurf"); self:bis("frei"); self.zustand = "frei"
    -- Ohne Glefe: ein Krallenhieb, wenn der Held kommt, dann ruft er sie zurück
    self.gang = { art = "steht" }; wait(0.35); self.gang = nil
    if self:abstand() < 4 and rand() < 0.6 then self:schlag("z_kralle"); self:bis("frei") end
    self.zustand = "angriff"; self:clip_an("z_rueckruf"); self.act = nil; self:bis("frei"); self:waffe_da(); self.zustand = "frei"
end
function B:mit_drache(n)
    self.zustand, self.zuletzt[n], self.drache_t = "angriff", self.uhr, self.uhr
    self.act = nil; self:clip_an("z_schrei"); self:bis("schrei"); self.weite = 5
    local a = tat(n)
    local dauer = if n == "schweif" then self.drache:schweif(self, a) else self.drache:atem(self, a)
    self:bis("frei"); self.zustand = "frei"
    -- Er hält Abstand, solange der Drache arbeitet
    local t = 0; while t < dauer - 1.6 do t += time.dt; self.gang = { art = if self:abstand() < 6 then "weg" else "kreist", seite = 1 }; wait(0) end
    self.gang = nil; self.weite = 0
end

-- ---------------------------------------------------------------- Wendepunkte
function B:wende()
    self.zustand, self.act = "wende", nil; self.f.verwundbar = 0.35; self.f.haltung_fest = true; self.tempo = 1
    emit("orun_wende", { b = self }); self:clip_an("entflammen", { fade = 0.25 }); self:bis("frei")
    self.stufe = 2; self.f.haltung_fest = false; self.f.haltung = self.f.max_haltung; self.f.verwundbar = 1; self.zustand = "frei"
    self.zuletzt.wirbel = nil; if self:abstand() > 9 then self:heran(1) end; self:kette("wirbel")
end
function B:aufbaeumen()
    self.zustand, self.act = "nova", nil; self.f.unverwundbar = 9; self.f.haltung_fest = true; self.tempo = 1
    -- In die Mitte, damit alle drei Kreise gleich weit weg sind
    if mag(flat(self.e.pos)) > 3 then W.rauch(self.e.pos + UP * 2.2, 40); self.e.visible = false; if self.waffe then self.waffe.visible = false end; wait(0.4); self.e:teleport(v3(0, 0, 0), yaw_to(v3(), self.h.e.pos)); self.e.visible = true; if self.waffe then self.waffe.visible = true end; W.rauch(UP * 2.2, 40) end
    self:clip_an("z_nova", { fade = 0.2 }); self:bis("aufschlag"); self.f.unverwundbar = 0; self.f.haltung_fest = false; self.stufe = 4; self.f.verwundbar = RHY[4].verwundbar
    self:grund(); self:bis("frei"); self.zustand = "frei"
end

-- ---------------------------------------------------------------- Einstecken
function B:getroffen(ev)
    local a, r = ev.act, ev.richtung; local stark = a.stark
    self.seit = 0
    W.treffer(ev.ort, r, stark); W.klang("treffer_ruestung", ev.ort); W.halt(if a.name == "geist" then 0.12 elseif stark then 0.085 else 0.045); W.beben(if stark then 0.34 else 0.16)
    self.e:flinch(r * (if stark then 5 else 2.2))
    if rand() < (if stark then 0.5 else 0.12) then W.klang("orun_schmerz", self.e.pos, { vol = 0.8, range = 60 }) end
    if a.name == "geist" and self.zustand ~= "opfer" and self.zustand ~= "bruch" and self.zustand ~= "nova" and self.zustand ~= "wende" and not self.f:tot() and self.f.haltung > 0 then self:taumeln() end
end
function B:traf(ev) self.traf_t = self.uhr end
function B:pariert(ev)
    self.f.haltung = math.max(0, self.f.haltung - (if ev.act.art == "schwer" then 32 else 42)); self.seit = 0; self.e:flinch(-dir_of(self.e.yaw) * 7)
    if self.f.haltung <= 0 then self:brechen() elseif ev.act.name == self.letzter and (ev.act.art == "umwerfen" or ev.act.name == "z_kralle") then self:taumeln() end
end
-- Nach einem Auftritt erst eine Atempause, damit der Held sich ordnen kann
function B:los(pause) self.lauf = go(function() if pause then self:lauern(pause) end; self:denken() end) end
function B:taumeln()
    if self.zustand == "bruch" or self.zustand == "opfer" or self.zustand == "wende" or self.zustand == "nova" or self.dash or self.zustand == "szene" then return end
    local ohne = self.ohne
    self:halt(); self.zustand = "taumelt"; self:clip_an(if self.stufe >= 3 then "z_taumeln" else "taumeln", { fade = 0.06 }); if ohne then self:neben(function() self:rueckruf(); self:waffe_da() end) end
    self.lauf = go(function() self:bis("frei"); wait(0.35); self:denken() end)
end
function B:brechen()
    if self.zustand == "bruch" or self.zustand == "opfer" or self.zustand == "nova" or self.f:tot() then return end
    self:halt(); if self.glefe and self.glefe.alive then self.glefe:remove(); self.glefe = nil end; self:waffe_da()
    self.zustand = "bruch"; self.f.haltung_fest = true; self.f.haltung = 0; self.tempo = 1; self:clip_an("bruch", { fade = 0.08, hold = true })
    W.klang("orun_schmerz", self.e.pos, { range = 90 }); W.zeitlupe(0.35, 0.35, 0.4); W.ring(boden(self.e.pos), 0.5, 5, 0.5, { 5, 3.6, 1.6, 0.9 }, 0.5); emit("orun_bricht", { b = self })
    self.lauf = go(function()
        self:bis("knie"); self.f.offen = true; self.e:base("am_boden"); wait(WERTE.gebrochen); self.f.offen = false
        self:clip_an("bruch_auf"); self:auf(); self:bis("frei"); self:denken()
    end)
end
function B:auf() self.f.haltung_fest = false; self.f.max_haltung *= 1 + WERTE.haltung_mehr; self.f.haltung = self.f.max_haltung; self:grund() end
-- Vollstreckung: beide Clips laufen im gleichen Takt
function B:opfern()
    self:halt(); self.zustand = "opfer"; self.f.offen = false; self.f.haltung_fest = true; self:clip_an("opfer", { fade = 0.12, hold = true })
    self.lauf = go(function() self:bis("frei"); if self.f.leben <= 0 then self.f.leben = 0; self:melden_fall() else self:auf(); self.zustand = "frei"; self:lauern(0.8); self:denken() end end)
end
function B:vollstreckt(was)
    if self.zustand ~= "opfer" then return end
    local s = self.h.WERTE.hiebe.vollstreckung[was]; local p = self.e:bone("chest"); local r = dir_of(self.h.e.yaw)
    kern.treffen(self.f, self.h.f, { name = "vollstreckung", schaden = s, haltung = 0, stark = true }, p, r); W.funken(p, -r, 70, { 2, 9, 5, 1 }); W.glut(p, 40, 4); W.licht(p - r, { 0.4, 1, 0.7 }, 240, 0.35, 16); W.klang("treffer_stein", p); W.beben(if was == "schnitt" then 0.9 else 0.5); if was == "schnitt" then W.zeitlupe(0.25, 0.28, 0.45) end
end
function B:fallen() if self.zustand == "opfer" then return end; self:melden_fall() end
function B:melden_fall()
    self:halt(); self:raeumen(); self.glefe = nil; self.zustand = "szene"; self.f.offen = false; self.f.haltung_fest = true; W.zeit_normal(); emit("orun_faellt", { b = self, stufe = self.stufe })
end

-- ---------------------------------------------------------------- Von außen
function B:warten() self:halt(); self.zustand = "wartet"; self.e:base("warten"); self.e:stop(0) end
function B:szene() self:halt(); self:raeumen(); self.zustand = "szene" end
function B:kaempfen(stufe)
    self:halt(); self.stufe = stufe or self.stufe; self.tempo = RHY[self.stufe].tempo; self.uhr = 0; self.drache_t = nil; self.zuletzt = {}
    if self.stufe >= 3 and not self.gewandelt then self.gewandelt = true; self.f.max, self.f.leben, self.f.gezeigt = WERTE.leben2, WERTE.leben2, WERTE.leben2; self.f.max_haltung, self.f.haltung = WERTE.haltung2, WERTE.haltung2; self.anzeigename = WERTE.name2; self.brennt = true; self.feuer = 1 end
    self:gestalt(self.stufe >= 3)
    self.f.haltung_fest = false; self.f.unverwundbar = 0; self.f.offen = false; self:grund(); self.e:stop(0.3)
    self:los(if self.stufe == 3 then 1.5 elseif self.stufe == 1 then 0.5 else nil)
end
function B:ruhe() self:halt(); self:raeumen(); self.zustand = "szene"; self:grund() end

-- ---------------------------------------------------------------- Jeden Schritt
function B:lenken(dt)
    local e, h = self.e, self.h; self.uhr += dt; self.seit = (self.seit or 9) + dt
    local d = self:abstand(); self.nah_t = if d < 3 then self.nah_t + dt else math.max(0, self.nah_t - dt * 2)
    if h.zustand == "heilen" and self.war ~= "heilen" then self.heil_t = 0 end; self.war = h.zustand; self.heil_t += dt
    -- Haltung erholt sich, wenn man ihn in Ruhe lässt
    if self.seit > 4 and not self.f.haltung_fest and self.f.haltung > 0 then self.f.haltung = math.min(self.f.max_haltung, self.f.haltung + WERTE.haltung_erholung * dt) end
    -- Verzögerter Schlag: der Arm hält kurz an und zittert
    if self.verzug_t > 0 then self.verzug_t -= dt; if self.verzug_t <= 0 then e.clip_speed = self.clip_tempo end end
    if self.drehrate > 0 and self.zustand == "angriff" then turn(e, yaw_to(e.pos, h.e.pos), self.drehrate * (if self.verzug_t > 0 then 0.35 else 1), dt) end
    if self.zielt and self.zustand == "angriff" and self.weg and self.weg > 0 then e.root_scale = clamp((d - self.zielab) / (self.weg * e.scale), -0.75, 1.35) end
    -- Sprung und Wirbel
    if self.schneidet and self.act then kern.schaft(self.f, h.f, self.act) end
    local g = self.flug
    if g then g.t += dt; local q = clamp(g.t / g.d, 0, 1); local p = lerp(g.a, g.z, q); e.pos = v3(p.x, e.pos.y, p.z) end
    if self.wirbelt then local r = norm(flat(h.e.pos - e.pos) + v3(0, 0, 0.001)); self.wr = if self.wr then norm(lerp(self.wr, r, 1 - math.exp(-1.7 * dt)) + v3(0, 0, 1e-4)) else r; e.vel = self.wr * (if d > 1.4 then 3.7 else 0.8) elseif self.wr then self.wr = nil; e.vel = v3() end
    -- Gehen
    local k = self.gang
    if k then
        local r = norm(flat(h.e.pos - e.pos) + v3(0, 0, 0.001)); local q = v3(-r.z, 0, r.x) * (k.seite or 1); local v = v3()
        if k.art == "heran" then v = r * GANG.schreiten elseif k.art == "eilt" then v = r * GANG.eilen elseif k.art == "weg" then v = r * -GANG.kreisen + q * 0.5 elseif k.art == "kreist" then v = q * GANG.kreisen + r * clamp((d - 5) * 0.5, -0.8, 1.0) end
        -- Vom Rand weg, sonst klemmt er sich fest
        local m = flat(e.pos); if mag(m) > 13 and k.art ~= "eilt" and k.art ~= "heran" then v -= norm(m) * 1.6 end
        e.vel = v
        if k.art ~= "ruht" then turn(e, yaw_to(e.pos, h.e.pos), (if self.stufe >= 3 then GANG.wenden2 else GANG.wenden) * (if k.art == "wendet" then 1.7 else 1), dt) end
    elseif self.zustand == "frei" and not self.wirbelt then e.vel = v3() end
    if self.zustand ~= "wartet" and self.zustand ~= "szene" then e:look(h.e) end
    if self.zustand ~= "szene" and self.zustand ~= "wartet" then kern.halten(e, 15.8) end
    -- Im Rauch bleibt er nie länger als anderthalb Sekunden
    self.weg_t = if e.visible then 0 else (self.weg_t or 0) + dt
    if self.weg_t > 1.5 then e.visible, e.hurtable, e.solid = true, true, true; if self.waffe and not self.ohne then self.waffe.visible = true end end
    self:brennen(dt)
end
-- Jadefeuer entlang der Klinge und an der Klaue
function B:brennen(dt)
    local e = self.e
    if self.brennt and e.visible and not self.ohne then
        self.feuer_t += dt * 110; local a, s = e:blade()
        while self.feuer_t > 1 do self.feuer_t -= 1; fx:burst{ kind = "flamme", pos = lerp(a, s, rand(0.5, 1)), count = 1, area = v3(0.05, 0.05, 0.05), vel = UP * 1.6, spread = 0.25, size = 0.21, grow = 0.4, life = 0.24, color = W.jade } end
        if rand() < dt * 9 then W.glut(lerp(a, s, rand()), 1, 0.8) end
        if self.stufe >= 3 and rand() < dt * 3 then W.knistern(lerp(a, s, rand()), lerp(a, s, rand()) + v3(rand(-0.5, 0.5), rand(-0.5, 0.5), rand(-0.5, 0.5)), 0.8) end
        self.lampe.pos = lerp(a, s, 0.6); self.lampe.power = 26 + 6 * math.sin(time.now * 13) + (self.lampe_plus or 0)
    else self.lampe.power = 0 end
    if self.krallt then local p = e:bone("hand_l"); fx:burst{ kind = "flamme", pos = p, count = 2, area = v3(0.15, 0.15, 0.15), vel = v3(), spread = 0.4, size = 0.32, grow = 0.4, life = 0.3, color = W.jade }; if rand() < dt * 9 then W.knistern(p, p + v3(rand(-0.9, 0.9), rand(-0.9, 0.9), rand(-0.9, 0.9)), 0.8) end end
end
return M
