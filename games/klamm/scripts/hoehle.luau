-- Die Höhle: vom Wasserfall durch den Stollen zum Tor, in den Tempel, zu Orun. Der Kampf selbst steht in ablauf.luau.
local ablauf, ort, strecke = require("ablauf"), require("hoehle_licht"), require("strecke")
local kern, K, A, W, held, story = require("kern"), require("kamera"), require("anzeige"), require("wirkung"), require("held"), require("skald/story")
local O = data("werte/hoehle")
local P = { ort = "stollen", t = 0 }
local h, s
local getan, tropfen, drache_da = {}, 1, false
local opt = {}
local function vek(t) return v3(t[1], t[2], t[3]) end
-- Im Stollen gilt die Mittellinie, ab dem Fuß der Treppe der Kreis der Arena
local function im_stollen(p) return p.z > 19.2 and math.abs(p.x) < 14 end

-- ---------------------------------------------------------------- Klang des Orts
local function klaenge(dt)
    local p = h.e.pos; local tief = clamp((44 - p.z) / 22, 0, 1); P.halle = tief; local laut = if ablauf.phase == "kampf" then 0.45 else 1
    audio:loop("vorhang", "wasserfall_innen", 0.7 * (1 - tief), 0.4, { pos = v3(-7.4, 3, 101), range = 34 })
    audio:loop("raum", "hoehle_raum", lerp(0.5, 0.7, tief) * laut, 0.8)
    audio:loop("zug", "hoehle_wind", lerp(0.35, 0.18, tief) * laut, 1)
    audio:loop("faelle", "fall_fern", 0.55 * tief * laut, 1, { pos = v3(-20, 6, -22), range = 80 })
    audio:loop("feuer_l", "feuerschale", 0.5 * tief * laut, 0.5, { pos = v3(-7.9, 1.6, 17.7), range = 22 })
    audio:loop("feuer_r", "feuerschale", 0.5 * tief * laut, 0.5, { pos = v3(7.9, 1.6, 17.7), range = 22 })
    audio:loop("jade", "jadefeuer", 0.5 * ort.jade_k, 0.6)
    tropfen -= dt
    if tropfen < 0 then tropfen = rand(0.7, 2.8); audio:play("hoehle_tropfen", { pos = p + dir_of(rand(0, 360)) * rand(3, 11) + UP * 1.5, vol = rand(0.25, 0.6) * laut, pitch = rand(0.85, 1.1), range = 30 }) end
end

-- ---------------------------------------------------------------- Was geschieht
local TUN = {}
function TUN.hinweis(o) A.hinweis(o.taste, o.text, o.dauer) end
function TUN.beben(o)
    audio:play(o.klang, { pos = v3(0, 8, 10), vol = 0.9, pitch = 0.6, range = 220 }); wait(0.35)
    ort.puls(1, 0.5); cam:shake(o.staerke); audio:play("stein_faellt", { pos = h.e.pos + dir_of(h.e.yaw) * 5 + UP * 2, vol = 0.6, range = 30 })
    -- Staub und kleine Steine lösen sich von der Decke
    for _ = 1, 16 do
        local q = h.e.pos + dir_of(h.e.yaw + rand(-50, 50)) * rand(1.5, 9) + UP * 3.6
        fx:burst{ kind = "staub", pos = q, count = 4, area = v3(0.8, 0.2, 0.8), vel = UP * -1.2, spread = 0.4, size = 0.25, grow = 3, life = 2.4, drag = 0.6, gravity = 0.4, color = { 0.4, 0.42, 0.42, 0.16 } }
        fx:burst{ kind = "brocken", pos = q, count = 4, area = v3(0.6, 0.1, 0.6), spread = 0.5, size = 0.02, life = 1.6, gravity = 9.8, color = { 0.2, 0.21, 0.21, 1 } }
        wait(rand(0.03, 0.12))
    end
    wait(2.5); ort.puls(0.2, 0.4)
end
-- Der Tempel erwacht: Schale um Schale fängt Feuer, während die Kamera durch die Halle zieht
local function erwachen()
    P.gesehen = true; store.klamm = { ort = "hoehle", tor = true }
    A.sperre = true; h:szene(true); play_music(nil, 0, 2)
    go(function() wait(1.6); ort.entzuenden(1.05); play_music("musik_hoehle", 0.6, 2) end)
    story.play("hoehle_blick")
    h:szene(false); h.e:teleport(s:ort(s.L[#s.L] - 16.2, 0), 0); s:suche(true); K.hinter(h.e, 0); A.sperre = nil
    A.name("Tempel der Quelle", "Tief unter der Klamm", 4.6)
end
local function ereignisse()
    for i, e in O.ereignis do if not getan[i] and s.s >= e.bei then getan[i] = true; go(TUN[e.was], e) end end
    if not P.gesehen and h.e.pos.z < O.tor then go(erwachen) end
end
-- ---------------------------------------------------------------- Der Ort kämpft mit
local function am_kampf()
    on("phase", function(ev)
        if ev.name == "szene" then opt.eingang, opt.eingang_yaw = v3(0, 0, 19), 0
        elseif ev.name == "eingang" then drache_da = false; if ort.jade_k > 0 then go(ort.warm, 0.05) end; ort.puls(0.2, 0.4)
        elseif ev.name == "kampf" then if ablauf.b.stufe >= 3 then ort.puls(1, 0.95) else ort.puls(0.35, 0.6) end end
    end)
    on("orun_wende", function() ort.puls(0.8, 0.8); go(function() wait(1.4); ort.steinschlag(4) end) end)
    on("orun_faellt", function(ev) if ev.stufe <= 2 then ort.puls(0, 0.3); go(function() wait(4.2); ort.jade(2.6); ort.puls(1, 0.9) end) end end)
    on("kampf_gewonnen", function() ort.puls(0, 0.3); go(ort.warm, 5) end)
    ort.aufprall = function(q, g)
        if ablauf.phase == "kampf" and ablauf.b.f then kern.flaeche(ablauf.b.f, { ort = flat(q), radius = 0.9 * g + 0.3, act = { name = "steinschlag", schaden = 14, haltung = 20, art = "leicht" }, hoehe = 2 }) end
    end
end
-- ---------------------------------------------------------------- Schluss
local function schluss()
    wait(9); P.ort = "ende"; P.te = 0; A.sperre = true; h:szene(true); K.grenze = 1e6
    local a = O.ende; local n = #a.ort
    K.moment(a.dauer, function(t)
        P.te = t; local x = smooth(t / a.dauer) * (n - 1); local i = math.min(math.floor(x) + 1, n - 1); local f = x - i + 1
        local function kurve(T) local function q(j) return vek(T[clamp(j, 1, n)]) end; local A0, B, C, D = q(i - 1), q(i), q(i + 1), q(i + 2); return (B * 2 + (C - A0) * f + (A0 * 2 - B * 5 + C * 4 - D) * f * f + (B * 3 - A0 - C * 3 + D) * f * f * f) * 0.5 end
        return kurve(a.ort), kurve(a.blick), lerp(a.offen[1], a.offen[2], x / (n - 1)), 0
    end, { ein = 5, abbruch = function() return P.te > 4 and input:pressed("skip") end })
    fade_to(0, 2.5); play_music(nil, 0, 2); store.klamm = nil; store.kampf = nil; world:load("klamm")
end
local function zeichne_ende()
    local a = O.ende; local d = a.dauer / (#a.text + 0.4)
    for i, z in a.text do
        local t = P.te - (i - 1) * d - 4; local k = clamp(math.min(t / 1.6, (d - 1.5 - t) / 1.6), 0, 1)
        if k > 0 then ui:gradient(0, 660, ui.width, 420, { 0, 0, 0, 0 }, { 0, 0, 0, 0.6 * k }, true); ui:text(ui.width / 2, 800, z[1], { size = 74, color = { 0.95, 0.93, 0.87, k }, align = 0.5, spacing = 10, shadow = 0.7 }); ui:text(ui.width / 2, 856, z[2], { size = 27, color = { 0.86, 0.72, 0.46, k }, align = 0.5, spacing = 4, shadow = 0.7 }) end
    end
end

-- ---------------------------------------------------------------- Von der Engine gerufen
local ruhig = 0
function start()
    world.fade = 0
    local tor = store.klamm and store.klamm.tor or (store.kampf and store.kampf.gesehen)
    held.WERTE.tempo.laufen = O.tempo
    s = strecke.neu("werte/stollen", world:find("held"), { von = O.von, rand = 0.35 })
    P.gesehen = tor; P.s, P.ort_licht = s, ort
    if tor then opt.eingang, opt.eingang_yaw = v3(0, 0, 19), 0 else opt.eingang, opt.eingang_yaw = s:ort(O.anfang), yaw_to(s:ort(O.anfang), s:ort(O.anfang + 4)) end
    opt.held, opt.orun, opt.titel, opt.sieg = "held", "orun", false, function() go(schluss) end
    ort.start(); if not tor then ort.dunkel() end; ort.puls(0.2, 0.4)
    am_kampf(); ablauf.start(opt); h = ablauf.h; P.h = h; s:suche(true)
    -- Wo der Held gehen darf
    local kreis = kern.halten
    kern.halten = function(e, r) if e == h.e and ablauf.phase ~= "kampf" and im_stollen(e.pos) then s:halte() else kreis(e, r or (if ablauf.phase == "kampf" then nil else 20)) end end
    go(function() wait(0.1); fade_to(1, 1.6) end)
end
-- Zum Prüfen: hin(40) = Meter im Stollen, abschnitt(1 … 4) = Teil des Kampfes
function hin(m) P.gesehen = s:ort(m).z < O.tor; for i, e in O.ereignis do getan[i] = e.bei <= m end; h.e:teleport(s:ort(m), yaw_to(s:ort(m), s:ort(m + 2))); s:suche(true); K.hinter(h.e, h.e.yaw); world.fade = 1 end
function abschnitt(n) opt.eingang, opt.eingang_yaw = v3(0, 0, 19), 0; P.gesehen = true; ablauf.springe(n) end
function licht(n, ...) go(ort[n], ...) end
function hoehle() return P end
function ende() go(schluss) end

function tick(dt)
    if not h then return end
    P.t += dt
    local drin = im_stollen(h.e.pos); local r = time.real_dt
    K.grenze = if ablauf.phase == "kampf" then 19.2 else 1e6
    if P.ort ~= "ende" then K.abstand = lerp(4.9, 2.9, clamp((h.e.pos.z - 27) / 8, 0, 1)); K.seite = lerp(0.42, 0.26, clamp((h.e.pos.z - 27) / 8, 0, 1)) end
    ablauf.tick(dt); ort.update(dt); klaenge(dt)
    world.env.exposure = lerp(O.hell[1], O.hell[2], clamp((46 - cam.pos.z) / 14, 0, 1))
    if ablauf.phase == "eingang" and drin and not story.active and not ablauf.pause then
        ereignisse()
        if math.abs(input.look_x) + math.abs(input.look_y) > 0.05 then ruhig = 0 else ruhig += r end
        if ruhig > 0.8 and h.wohin then
            local d = wrap(yaw_to(h.e.pos, s:ort(math.min(s.s + 2.8, s.L[#s.L]))) - K.yaw)
            if math.abs(d) < 100 then K.yaw += d * (1 - math.exp(-2.2 * clamp(ruhig - 0.8, 0, 1) * r)) end
        end
        if not K.gelenkt() then cam.pos = s:innen(cam.pos, 0.45) end
    end
    -- Bricht der Drache durch die Öffnung, stürzt der Rand mit herab
    local d = ablauf.b.drache
    if d and d:da() ~= drache_da then drache_da = d:da(); if drache_da then go(function() wait(1.0); ort.steinschlag(7) end) end end
end
function draw()
    if not h then return end
    ablauf.draw()
    if P.ort == "ende" then zeichne_ende() end
end
