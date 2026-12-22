-- Der Held in den Händen des Spielers. Alle Zahlen in werte/held.toml, alle Bewegungen in anims/held.toml.
--   local held = require("held"); local h = held.neu(world:find("held")); function tick(dt) h:lenken(dt, ziel) end
-- ziel ist der anvisierte Gegner (Kämpfer aus kern) oder nil. h.gesperrt = true nimmt dem Spieler die Steuerung.
local kern, wirkung = require("kern"), require("wirkung")
local WERTE = data("werte/held")
local E, A, T, R = WERTE.eingabe, WERTE.abwehr, WERTE.tempo, WERTE.ausdauer_regeln
local H = {}; H.__index = H
local M = { WERTE = WERTE }
local mag, norm = vector.magnitude, vector.normalize
-- Was jeder Zustand zulässt, sobald das Zeichen "weg" gefallen ist. Nach "frei" geht alles.
local REGELN = {
    hieb = { dodge = true, block = true, jump = true },
    schwer = { dodge = true, block = true },
    laden = { dodge = true, immer = true },
    schritt = { attack = true, heavy = true, jump = true, block = true, heal = true },
    rolle = { attack = true, heavy = true, block = true, dodge = true },
    parade = { attack = true, heavy = true, dodge = true, block = true },
    blocktreffer = { attack = true, dodge = true, block = true },
    treffer = { dodge = true, block = true },
    heilen = { dodge = true, block = true, attack = true },
    landen = { attack = true, dodge = true, block = true, heavy = true },
    geist = { dodge = true, block = true },
    aufstehen = { dodge = true, block = true, attack = true },
    bruch = { dodge = true },
}
local TASTEN = { "attack", "heavy", "dodge", "jump", "heal" }

function M.neu(e)
    local f = kern.neu(e, { leben = WERTE.leben, haltung = 100, team = "held" })
    f.haltung_fest = true
    local h = setmetatable({ WERTE = WERTE, e = e, f = f, ausdauer = WERTE.ausdauer, max_ausdauer = WERTE.ausdauer, fokus = 0, max_fokus = WERTE.fokus, flaschen = WERTE.flaschen, zustand = "frei", t = 0, merk = nil, merk_t = 0, kette = 0, kette_t = 0,
        warte = 0, weg = false, frei = false, konter = 0, blockt = 0, luft_t = 0, drehrate = 0, im_kampf = false, gewohnheit = {}, tod_t = 0 }, H)
    f.abwehr = function(_, act, von, ort, r) return h:abwehren(act, von, ort, r) end
    f.zeichen = function(_, n, w) h:zeichen(n, w) end
    f.fertig = function(_, c) h:fertig(c) end
    on("treffer", function(ev)
        if ev.f == f then h:getroffen(ev) elseif ev.von == f and ev.act.name ~= "geist" then h:fokus_plus(if ev.act.stark then WERTE.fokus_regeln.schwer else WERTE.fokus_regeln.leicht) end
    end)
    on("gefallen", function(ev) if ev.f == f then h:sterben() end end)
    M.h = h
    return h
end
-- Gewohnheiten des Spielers für den Boss: jede Art von Tat mit Zeitstempel
function H:merke(was) local g = self.gewohnheit; table.insert(g, { was, time.now }); if #g > 40 then table.remove(g, 1) end end
function H:oft(was, s) local n = 0; for _, g in self.gewohnheit do if g[1] == was and time.now - g[2] < s then n += 1 end end return n end

-- ---------------------------------------------------------------- Zustände
function H:setze(z, clip, o)
    o = o or {}
    self.f:stumpf(); wirkung.spur_aus(self.e)
    self.zustand, self.t, self.weg, self.frei, self.drehrate, self.act = z, 0, false, false, o.dreh or 0, o.act
    self.e.vel = v3(); self.e.root_scale = o.weite or 1
    self.clip = clip
    return self.e:play(clip, { fade = o.fade or 0.10, speed = o.tempo or 1, start = o.start or 0, hold = o.hold })
end
function H:loese(fade)
    self.f:stumpf(); wirkung.spur_aus(self.e)
    self.zustand, self.t, self.weg, self.frei, self.drehrate, self.act = "frei", 0, true, true, 0, nil
    self.e.root_scale = 1; self.e:stop(fade or 0.2)
end
function H:fertig(clip)
    if clip ~= self.clip or self.zustand == "tot" or self.zustand == "szene" or self.zustand == "gegriffen" then return end
    if self.zustand == "boden" then return end
    if self.zustand == "luft" then return end
    self.zustand, self.act, self.weg, self.frei, self.drehrate = "frei", nil, true, true, 0
    self.e.root_scale = 1; wirkung.spur_aus(self.e)
end
function H:darf(was)
    if self.zustand == "frei" then return true end
    local r = REGELN[self.zustand]
    if not r then return false end
    if self.frei then return true end
    if r.immer and r[was] then return true end
    -- Ein eben begonnener Hieb lässt sich noch in ein Ausweichen umlenken
    if was == "dodge" and self.zustand == "hieb" and self.t < E.frueh then return true end
    if was == "dodge" and self.zustand == "schritt" and self.t > 0.17 then return true end
    return self.weg and r[was] or false
end
function H:zahle(n) self.ausdauer = math.max(R.tiefst, self.ausdauer - n); self.warte = R.pause end
function H:kann() return self.ausdauer >= R.mindest end

-- ---------------------------------------------------------------- Taten
-- Ausfallschritt so lang, dass die Klinge sitzt
function H:weite(ziel, weg, ab)
    if not ziel then return 1 end
    local d = dist(self.e.pos, ziel.e.pos)
    if d > weg * 1.7 + ab + 1.2 then return 1 end
    return clamp((d - ab) / weg, 0.25, 1.55)
end
local WEG = { hieb1 = 0.68, hieb2 = 0.61, hieb3 = 0.80, hieb3b = 1.03, hieb4 = 1.15, hieb5 = 1.13, schwer = 1.20, schwer_voll = 2.09, lauf_hieb = 2.36, geist = 0.71 }
function H:hieb(name, zustand, o)
    o = o or {}
    local w = WERTE.hiebe[name]
    self:zahle(w.ausdauer or 0); self:merke("hieb")
    local act = { name = name, schaden = w.schaden * (o.faktor or 1), haltung = w.haltung * (o.faktor or 1), stark = w.stark, radius = 0.17 }
    if self.konter > 0 then act.schaden *= A.konter; act.konter = true; self.konter = 0 end
    self:setze(zustand or "hieb", name, { act = act, dreh = T.wenden_ziel, fade = o.fade or 0.07, start = o.start, tempo = o.tempo, weite = self:weite(self.ziel, WEG[name] or 1, if name == "hieb4" then 1.75 else 1.5) })
    self.hiebnr = (self.hiebnr or 0) + 1
end
function H:leichter()
    if not self:kann() then return false end
    if self.zustand == "luft" then return self:sprunghieb() end
    if self.rennt and self.tempo_jetzt > 5.4 then self.kette = 0; self:hieb("lauf_hieb"); return true end
    local k = self.kette
    local spaet = self.zustand == "frei" and self.kette_t > 0.16
    if k == 2 and spaet and self.kette_t < E.kette + 0.25 then self.kette = 3; self:hieb("hieb3b"); return true end
    if self.kette_t > E.kette or k >= 5 then k = 0 end
    self.kette = k + 1
    self:hieb("hieb" .. self.kette, nil, { fade = if k == 0 then 0.09 else 0.05 })
    return true
end
function H:sprunghieb()
    if self.sprung_schlug then return false end
    self.sprung_schlug = true
    self:hieb("sprung_hieb", "luft"); self.zustand = "luft"; self.schlagt = true
    -- Der Schlag zieht nach unten, damit Klinge und Füße zusammen ankommen
    self.e.jump = math.min(self.e.jump, -2.2)
    return true
end
function H:laden()
    if not self:kann() then return false end
    self.kette = 0; self:zahle(4); self:setze("laden", "laden", { dreh = 420, fade = 0.12 }); self.stufe = 0
    return true
end
function H:entladen()
    local s = self.stufe
    if s >= 2 then self:hieb("schwer_voll", "schwer", { fade = 0.04 }) else self:hieb("schwer", "schwer", { fade = 0.05, faktor = if s == 1 then WERTE.laden.stufe1 else 1 }) end
    self.kette = 0
end
function H:ausweichen()
    if not self:kann() then return false end
    self.konter = 0
    local r = self.wohin
    self:merke("ausweichen")
    if self.zustand == "schritt" then
        -- Zweimal gedrückt: Rolle, in Laufrichtung
        local y = if r then yaw_to(v3(), r) elseif self.schritt_yaw then self.schritt_yaw else self.e.yaw
        self:zahle(R.rolle); self:setze("rolle", "rolle", { fade = 0.06 }); self.e.yaw = y
        self.f.unverwundbar = A.rolle_unverwundbar[2]; self.ist_perfekt = true
        return true
    end
    self:zahle(R.schritt)
    local clip, achse = "schritt_h", 180
    if r then
        local y = yaw_to(v3(), r)
        if self.ziel and not self.rennt then
            local w = wrap(y - self.e.yaw)
            if math.abs(w) < 45 then clip, achse = "schritt_v", 0 elseif math.abs(w) > 135 then clip, achse = "schritt_h", 180 elseif w > 0 then clip, achse = "schritt_l", 90 else clip, achse = "schritt_r", -90 end
        else clip, achse = "schritt_v", 0 end
        self.schritt_yaw = y; self.zielyaw = y - achse
    else self.schritt_yaw = self.e.yaw + 180; self.zielyaw = self.e.yaw end
    self:setze("schritt", clip, { fade = 0.05 })
    self.f.unverwundbar = A.schritt_unverwundbar[2]; self.ist_perfekt = false
    return true
end
function H:springen()
    if not self:kann() then return false end
    self:zahle(R.sprung); local v = self.e.vel
    self:setze("luft", "absprung", { hold = true, fade = 0.08, start = 0.06 })
    self.e.jump = 6.4; self.e.vel = v; self.luft_v = v; self.sprung_schlug, self.schlagt, self.luft_t = false, false, 0
    wirkung.klang("held_laut", self.e.pos, { vol = 0.5 }); wirkung.staub(self.e.pos, 4, 0.12)
    return true
end
function H:heilen()
    if self.flaschen <= 0 then wirkung.klang("ui_zurueck"); return true end
    self:setze("heilen", "heilen", { fade = 0.12 }); self:merke("heilen")
    return true
end
function H:geist()
    if self.fokus < WERTE.fokus_regeln.geist then return false end
    self.fokus -= WERTE.fokus_regeln.geist
    self:hieb("geist", "geist", { fade = 0.12 }); self.act.schaden = nil
    self.f.unverwundbar = 1.15; self.kette = 0
    emit("geist_beginnt", { h = self })
    return true
end
-- Vor einem knienden Riesen: Vollstreckung
function H:vollstrecken(ziel)
    self.gesperrt_bis = time.now + 3.0
    self.e:teleport(ziel.e.pos + dir_of(ziel.e.yaw) * 2.45, wrap(ziel.e.yaw + 180))
    self:setze("vollstrecken", "vollstreckung", { fade = 0.12 }); self.f.unverwundbar = 4; self.kette = 0
    emit("vollstreckung", { h = self, ziel = ziel })
end

-- ---------------------------------------------------------------- Einstecken
function H:abwehren(act, von, ort, r)
    if self.zustand == "tot" or self.zustand == "szene" or self.zustand == "vollstrecken" then return "daneben" end
    if self.f.unverwundbar > 0 then
        local aus = self.zustand == "schritt" or self.zustand == "rolle"
        if aus and self.t < A.perfekt and not self.ist_perfekt then
            self.ist_perfekt = true; self.konter = A.konter_zeit; self.ausdauer = math.min(self.max_ausdauer, self.ausdauer + 26); self:fokus_plus(WERTE.fokus_regeln.perfekt)
            self.f.unverwundbar = math.max(self.f.unverwundbar, 0.5)
            wirkung.zeitlupe(A.zeitlupe, A.zeitlupe_dauer, 0.3); wirkung.klang("perfekt", nil, { vol = 0.8 }); wirkung.kante = 0.5
            emit("perfekt", { h = self, von = von, act = act })
        end
        return "daneben"
    end
    local vorn = von == nil or math.abs(wrap(yaw_to(self.e.pos, von.e.pos) - self.e.yaw)) < 80
    if self.haelt and vorn and act.art ~= "griff" and not act.unblockbar and (self.zustand == "block" or self.zustand == "blocktreffer" or self.zustand == "parade") then
        if self.blockt <= A.parade and not act.unparierbar then
            self:setze("parade", "parade", { fade = 0.03 }); self.f.unverwundbar = 0.35; self.blockt = 9
            self.ausdauer = math.min(self.max_ausdauer, self.ausdauer + 18); self:fokus_plus(WERTE.fokus_regeln.parade); self:merke("parade"); self.konter = 1.2
            wirkung.klang("parade", ort, { vol = 1 }); wirkung.abgewehrt(ort, -r, true); wirkung.halt(0.13); wirkung.beben(0.5)
            return "parade"
        end
        self:merke("block")
        self.f.leben = math.max(1, self.f.leben - act.schaden * A.block_schaden); self.ausdauer -= (act.haltung or 20) * A.block_ausdauer; self.warte = R.pause + 0.25
        wirkung.klang("block", ort); wirkung.abgewehrt(ort, -r, false); wirkung.halt(0.05); wirkung.beben(0.35)
        if self.ausdauer <= 0 then self.ausdauer = 0; self:setze("bruch", "block_bruch", { fade = 0.05 }); self.haelt = false; wirkung.klang("held_schmerz", self.e.pos)
        else self:setze("blocktreffer", "block_treffer", { fade = 0.03, weite = clamp((act.haltung or 20) / 26, 0.6, 2.2) }) end
        return "block"
    end
    if act.art == "griff" then return "gegriffen" end
    return "durch"
end
-- Reaktion auf einen Treffer, nach dem Schaden
function H:getroffen(ev)
    local act, r = ev.act, flat(ev.richtung)
    local von = ev.von and ev.von.e.pos or (self.e.pos - r)
    local art = act.art or "leicht"
    self.merk = nil; self.kette = 0; self:merke("treffer")
    wirkung.verletzt(ev.ort, if mag(r) > 0.1 then norm(r) else UP, art ~= "leicht")
    wirkung.klang("treffer_fleisch", ev.ort); wirkung.klang("held_schmerz", self.e.pos, { vol = 0.9 })
    wirkung.halt(if art == "leicht" then 0.05 else 0.10); wirkung.beben(if art == "leicht" then 0.35 else 0.8)
    if self.f:tot() then return end
    if self.zustand == "gegriffen" then return end
    self.e.yaw = yaw_to(self.e.pos, von); self.haelt = false
    if not self.e.grounded and art ~= "schleudern" then art = "umwerfen" end
    if art == "leicht" then self:setze("treffer", "treffer_leicht", { fade = 0.04 }); self.f.unverwundbar = A.nach_treffer * 0.8
    elseif art == "schwer" then self:setze("treffer", "treffer_schwer", { fade = 0.04 }); self.f.unverwundbar = A.nach_treffer + 0.25
    elseif art == "umwerfen" then self:setze("boden", "umgeworfen", { fade = 0.05, hold = true }); self.f.unverwundbar = 3
    else
        self:setze("boden", "geschleudert", { fade = 0.05, hold = true }); self.f.unverwundbar = 4; self.fliegt = true
        self.e.jump = 7.2; self.flug = dir_of(self.e.yaw) * -(act.wurf or 7.5)
    end
end
function H:sterben()
    self:setze("tot", if self.zustand == "boden" or not self.e.grounded then "umgeworfen" else "tod", { fade = 0.08, hold = true })
    self.e.hurtable = false; wirkung.zeit_normal(); wirkung.klang("tod_held", self.e.pos)
end
function H:fokus_plus(n) self.fokus = math.min(self.max_fokus, self.fokus + n) end

-- ---------------------------------------------------------------- Zeichen aus den Clips
function H:zeichen(n, wert)
    local e = self.e
    if n == "an" then
        local a = self.act
        if a and a.schaden then
            self.f:scharf(a)
            wirkung.spur(e, if a.konter then { 5, 3.6, 1.6, 0.9 } elseif self.zustand == "schwer" then { 2.4, 2.2, 1.9, 0.8 } else { 1.1, 1.15, 1.25, 0.5 }, if self.zustand == "schwer" then 0.24 else 0.15, 0.4)
            wirkung.klang(if a.stark then "hieb_schwer" else "hieb", e.pos, { vol = 0.8 })
            if a.stark or rand() < 0.35 then wirkung.klang("held_laut", e.pos, { vol = 0.6 }) end
        end
    elseif n == "aus" then wirkung.spur_aus(e)
    elseif n == "weg" then self.weg = true
    elseif n == "frei" then self.frei = true; self.kette_t = 0
    elseif n == "drehen_aus" then self.drehrate = 0
    elseif n == "wisch" then wirkung.klang("ausweichen", e.pos, { vol = 0.7 }); wirkung.staub(e.pos, 6, 0.16, 1.2)
    elseif n == "rolle" then wirkung.staub(e.pos, 4, 0.13, 1)
    elseif n == "bereit" then self.bereit = true
    elseif n == "stufe1" or n == "stufe2" then
        self.stufe = if n == "stufe1" then 1 else 2
        local a, b = e:blade(); wirkung.licht(b, { 1, 0.85, 0.6 }, 30 * self.stufe, 0.3, 7); wirkung.klang("ruestung", e.pos, { pitch = 0.8 + 0.3 * self.stufe })
        fx:burst{ kind = "funke", pos = b, count = 10 * self.stufe, spread = 1.6, vel = UP, size = 0.008, life = 0.4, gravity = 3, color = { 6, 4.6, 2.6, 1 } }
    elseif n == "aufschlag" and self.act then
        local _, b = e:blade(); local p = v3(b.x, world:ground(b.x, b.z), b.z)
        wirkung.funken(p + UP * 0.05, UP, 24); wirkung.staub(p, 7, 0.18); wirkung.steine(p, 7, 3.5); wirkung.beben(0.3); wirkung.klang("klinge_fels", p, { vol = 0.7 })
        if self.clip == "schwer_voll" then wirkung.zeichen("riss", p, rand(0, 360), 0.8, 3, { glut = 0 }); wirkung.beben(0.35) end
    elseif n == "schluck" then
        self.flaschen -= 1; wirkung.klang("heilen", e.pos); emit("geheilt", { h = self })
        local rest, d = WERTE.heilung.menge, WERTE.heilung.dauer
        go(function() local t = 0; while t < d and not self.f:tot() do local s = math.min(time.dt, d - t); t += s; self.f:heilen(rest * s / d); wait(0) end end)
        fx:burst{ kind = "glut", pos = e.pos + UP * 0.9, count = 26, area = v3(0.35, 0.6, 0.35), vel = UP * 1.1, spread = 0.5, size = 0.012, life = 1.3, color = { 6, 4.4, 2, 1 } }
        wirkung.licht(e.pos + UP * 1.2, { 1, 0.8, 0.5 }, 26, 0.9, 6)
    elseif n == "aufprall" then wirkung.staub(e.pos, 14, 0.24, 2); wirkung.klang("ruestung", e.pos, { vol = 1 }); wirkung.beben(0.4)
    elseif n == "knie" then wirkung.klang("ruestung", e.pos); wirkung.staub(e.pos, 6, 0.14) end
end

-- ---------------------------------------------------------------- Jeden Schritt
-- ziel: Kämpfer oder nil. o.kamera_yaw überschreibt die Blickrichtung
function H:lenken(dt, ziel)
    local e = self.e
    self.t += dt; self.ziel = ziel; self.merk_t -= dt; self.konter = math.max(0, self.konter - dt)
    if self.zustand == "frei" then self.kette_t += dt elseif self.frei then self.kette_t += dt end
    -- Ausdauer
    self.warte = math.max(0, self.warte - dt)
    if self.warte <= 0 and not self.rennt and self.zustand ~= "laden" then self.ausdauer = math.min(self.max_ausdauer, self.ausdauer + (if self.haelt then R.erholung_block else R.erholung) * dt) end
    if self.zustand == "tot" or self.zustand == "szene" or self.zustand == "gegriffen" then return end
    -- Stock zu Weltrichtung
    local bk = flat(cam.target - cam.pos); bk = if mag(bk) > 0.01 then norm(bk) else v3(0, 0, -1)
    local s = v3(bk.x * input.y - bk.z * input.x, 0, bk.z * input.y + bk.x * input.x)
    local l = math.min(mag(s), 1)
    if self.gesperrt or (self.gesperrt_bis and time.now < self.gesperrt_bis) then l = 0 end
    self.wohin = if l > 0.2 then norm(s) else nil
    -- Tasten merken
    if not self.gesperrt then
        for _, k in TASTEN do if input:pressed(k) then self.merk, self.merk_t = k, E.puffer end end
        -- Am Steuerkreuz nach oben: trinken
        if input.pad and input:pressed("up") and math.abs(input.y) < 0.3 then self.merk, self.merk_t = "heal", E.puffer end
        local geist = (input:pressed("use") and not input.pad and self.im_kampf) or (input:down("block") and input:pressed("heavy"))
        if geist and self.fokus >= WERTE.fokus_regeln.geist then self.merk, self.merk_t = "geist", E.puffer end
        local halt = input:down("block")
        if halt and not self.haelt_alt then self.blockt = 0; self.haelt_frisch = 0.22 end
        self.haelt_alt = halt; self.haelt_wunsch = halt
    else self.merk, self.haelt_wunsch, self.haelt_alt = nil, false, false end
    self.blockt += dt
    if self.merk and self.merk_t < 0 then self.merk = nil end
    -- Vollstreckung geht vor
    if self.merk == "attack" and ziel and ziel.offen and self:darf("attack") and dist(e.pos, ziel.e.pos) < 4.4 and math.abs(wrap(yaw_to(ziel.e.pos, e.pos) - ziel.e.yaw)) < 75 then self.merk = nil; self:vollstrecken(ziel); return end
    if self.merk then
        local k, ok = self.merk, false
        if self.zustand == "luft" then if k == "attack" or k == "heavy" then ok = self:sprunghieb() end
        elseif self:darf(if k == "geist" then "attack" else k) then
            if k == "attack" then ok = self:leichter() elseif k == "heavy" then ok = self:laden() elseif k == "dodge" then ok = self:ausweichen()
            elseif k == "jump" then ok = self:springen() elseif k == "heal" then ok = self:heilen() elseif k == "geist" then ok = self:geist() end
        end
        if ok then self.merk = nil end
    end
    local z = self.zustand
    -- Zielen im Ausholen
    if self.drehrate > 0 then
        local y = if ziel then yaw_to(e.pos, ziel.e.pos) elseif self.wohin then yaw_to(v3(), self.wohin) else e.yaw
        turn(e, y, self.drehrate, dt)
    end
    if z == "schritt" and self.zielyaw and self.t < 0.12 then turn(e, self.zielyaw, 1500, dt) end
    -- Laden: Loslassen löst den Hieb
    if z == "laden" then
        if (not input:down("heavy") and self.bereit) or self.t > 2.5 then self.bereit = false; self:entladen() end
        return
    end
    self.bereit = false
    -- In der Luft
    if z == "luft" then
        self.luft_t += dt
        e.vel = (self.luft_v or v3()) + (if self.wohin then self.wohin * 1.4 else v3())
        if e.grounded and self.luft_t > 0.12 then
            wirkung.staub(e.pos, 8, 0.16); wirkung.klang("schritt_stein", e.pos)
            if self.schlagt then self.zustand = "hieb"; self.kette = 0; e.vel = v3() else self:setze("landen", "landen", { fade = 0.05, weite = 0 }) end
        end
        return
    end
    -- Am Boden liegen, geschleudert werden
    if z == "boden" then
        if self.fliegt then
            e.vel = self.flug * math.max(0, 1 - self.t * 0.55)
            if e.grounded and self.t > 0.2 then
                self.fliegt = false; e.vel = v3(); wirkung.staub(e.pos, 18, 0.26, 2.4); wirkung.beben(0.5); wirkung.klang("ruestung", e.pos); wirkung.klang("treffer_stein", e.pos)
                self.clip = "umgeworfen"; e:play("umgeworfen", { start = 0.42, fade = 0.08, hold = true }); self.t = 0.42; self.e.root_scale = 0.8
            end
            return
        end
        local rolle = self.merk == "dodge" and self.t > 0.62
        if rolle then self.merk = nil; self.zustand = "schritt"; self:ausweichen(); return end
        if self.t > 1.05 then self:setze("aufstehen", "aufstehen", { fade = 0.12 }); self.f.unverwundbar = 0.95 + A.nach_aufstehen end
        return
    end
    -- Block halten
    if z == "frei" or z == "block" or ((z == "parade" or z == "blocktreffer") and self.frei) or (self.weg and REGELN[z] and REGELN[z].block and self.haelt_wunsch and self.haelt_frisch) then
        if self.haelt_wunsch and self.ausdauer > 0 then
            if z ~= "block" then if z ~= "frei" then self:loese(0.10) end; self.zustand = "block"; self.weg, self.frei = true, true end
            self.haelt = true
        elseif z == "block" then self.zustand = "frei"; self.haelt = false else self.haelt = false end
    end
    z = self.zustand
    e:base(if z == "block" then "block" elseif self.im_kampf or ziel then "kampf" else "stand")
    -- Laufen bricht den Ausklang eines Hiebs ab
    if z ~= "frei" and z ~= "block" and self.frei and self.wohin and z ~= "vollstrecken" then self:loese(0.22); z = "frei" end
    local geht = z == "frei" or z == "block" or z == "heilen"
    if not geht then self.rennt = false; self.tempo_jetzt = 0; return end
    local v = 0
    self.rennt = false
    if self.wohin then
        if z == "heilen" then v = T.heilen elseif z == "block" then v = T.block elseif input:down("walk") then v = T.gehen
        elseif input:down("sprint") and self.ausdauer > 0 and not self.atemlos then v = T.rennen; self.rennt = true
        else v = T.laufen * (if l < 0.6 then 0.45 else 1) end
    end
    if self.rennt then self.ausdauer -= R.rennen * dt; self.warte = 0.25; if self.ausdauer <= 0 then self.atemlos = true end end
    if self.atemlos and not input:down("sprint") or self.ausdauer > 30 then self.atemlos = false end
    e.vel = if self.wohin then self.wohin * v else v3()
    self.tempo_jetzt = mag(flat(e.vel))
    if ziel and not self.rennt then turn(e, yaw_to(e.pos, ziel.e.pos), T.wenden, dt) elseif self.wohin then turn(e, yaw_to(v3(), self.wohin), T.wenden, dt) end
end
-- Alles auf Anfang, für einen neuen Versuch
function H:neu(p, yaw)
    local e, f = self.e, self.f
    self:loese(0); e:teleport(p, yaw); e.solid, e.hurtable, e.frozen = true, true, false
    f.leben, f.gezeigt, f.unverwundbar = f.max, f.max, 0
    self.ausdauer, self.fokus, self.flaschen, self.konter, self.merk, self.kette, self.gewohnheit, self.gesperrt, self.gesperrt_bis, self.fliegt, self.haelt, self.im_kampf = self.max_ausdauer, 0, WERTE.flaschen, 0, nil, 0, {}, false, nil, false, false, false
end
-- Für Szenen: Steuerung abgeben und wieder nehmen
function H:szene(an) if an then self:loese(0.2); self.zustand = "szene"; self.e.vel = v3() else self:loese(0.25) end end
return M
