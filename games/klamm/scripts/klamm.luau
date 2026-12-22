-- Die Klamm: der Weg vom Taleingang am Fluss entlang, am Standbild vorbei, durch den Wasserfall in den Berg.
-- Was wo geschieht, steht in werte/klamm.toml. film() zeigt statt des Spiels den Flug mit dem Wanderer (wanderung.luau).
local kern, W, K, A, held = require("kern"), require("wirkung"), require("kamera"), require("anzeige"), require("held")
local strecke, himmel, flug = require("strecke"), require("himmel"), require("drachenflug")
local wanderung = require("wanderung")
local O = data("werte/klamm")
local mag, norm = vector.magnitude, vector.normalize
local P = { phase = "aus", t = 0 }
local h, s, film
local getan, tropfen, spritz = {}, 0, 0
local lesen, naechste = nil, nil
local function vek(t) return v3(t[1], t[2], t[3]) end
local function setze(p) P.phase, P.t = p, 0; emit("phase", { name = p }) end
A.TASTE.gehen = { "W A S D", "Stick links" }

-- ---------------------------------------------------------------- Klang
local function klaenge(dt)
    local ort = if h and P.phase ~= "titel" then h.e.pos else cam.pos
    local innen = clamp((O.mund - ort.z) / 4, 0, 1); P.innen = innen
    local z = clamp(cam.pos.z, -16, 90); local fern = clamp((ort.z - 6) / 40, 0, 1)
    audio:loop("bach", "bach", 0.55 * (1 - 0.85 * innen), 0.3, { pos = v3(wanderung.fluss_x(z), -1, z), range = 24 })
    audio:loop("fall_links", "fall", lerp(0.95, 0.5, innen), 0.3, { pos = v3(-11.6, if innen > 0 then 1.5 else 3, -44.6), range = 58 })
    audio:loop("fall_rechts", "fall_fern", lerp(0.6, 0.12, innen), 0.4, { pos = v3(10.2, 4, -48), range = 130 })
    audio:loop("wind", "wind_klamm", 0.42 * (1 - innen) * lerp(0.75, 1, fern), 0.6)
    audio:loop("voegel", "voegel_klamm", 0.32 * (1 - innen) * fern, 1)
    audio:loop("raum", "hoehle_raum", 0.55 * innen, 0.8); audio:loop("zug", "hoehle_wind", 0.3 * innen, 1)
    if s and innen < 1 then
        local m = math.max(1, math.floor(s.s / 26 + 0.5)) * 26; local q = s:ort(math.min(m, s.L[#s.L]), -4)
        audio:loop("laub", "blaetter", 0.35 * (1 - innen), 1.5, { pos = q + UP * 5, range = 20 })
        audio:loop("grillen", "insekten", 0.16 * (1 - innen), 1.5, { pos = q + UP * 0.4, range = 15 })
    else audio:loop("laub", "blaetter", 0, 1); audio:loop("grillen", "insekten", 0, 1) end
    if innen > 0.5 then tropfen -= dt; if tropfen < 0 then tropfen = rand(0.8, 2.6); audio:play("hoehle_tropfen", { pos = ort + dir_of(rand(0, 360)) * rand(3, 8) + UP * 1.5, vol = rand(0.3, 0.6), pitch = rand(0.9, 1.1), range = 26 }) end end
end

-- ---------------------------------------------------------------- Was geschieht
local TUN = {}
function TUN.scheuche(o) himmel.scheuche(vek(o.ort), vek(o.richtung), o.zahl or 14) end
function TUN.hinweis(o) A.hinweis(o.taste, o.text, o.dauer) end
function TUN.vorbei(o)
    -- Von hinten über den Spieler, dem Lauf des Flusses nach
    local v, w = o.v or 66, {}
    local z = h.e.pos.z
    for i, k in { { 190, 96, 0.8 }, { 110, 52, 0.9 }, { 52, 21, 1 }, { 18, 11, 1 }, { -12, 8.6, 1 }, { -36, 11, 0.94 }, { -60, 19, 0.8 }, { -84, 40, 0.65 }, { -120, 74, 0.6 }, { -210, 120, 0.7 } } do w[i] = { v3(wanderung.fluss_x(math.min(z + k[1], 70)) + (if i > 7 then (i - 7) * 9 else 0), k[2], z + k[1]), v * k[3] } end
    P.drache = himmel.regie{ was = "vorbei", ort = h.e.pos + UP, richtung = v3(0, 0, -1), v = v, weg = w }
    go(function()
        local d, da = P.drache, false; P.staunt = time.now + 9
        while d.e.alive and d.p do
            local a = d.p[1] - h.e.pos
            if mag(a) < 60 then h.e:look(d.p[1]) end
            -- Der Blick hebt sich mit, solange der Spieler die Kamera nicht selbst führt
            if a.z < 6 and a.z > -95 and mag(a) < 110 and math.abs(input.look_x) + math.abs(input.look_y) < 0.4 then K.pitch = damp(K.pitch, -13, 2.6, time.dt); P.hob = true elseif P.hob and a.z <= -95 then K.pitch = damp(K.pitch, 7, 1.4, time.dt) end
            if not da and mag(a) < 40 then
                -- Der Luftzug reißt Laub mit und drückt das Wasser
                da = true; h.e:flinch(v3(0, -0.6, -1.4))
                go(function() for _ = 1, 26 do local p = h.e.pos + v3(rand(-7, 9), rand(0.2, 5), rand(-4, 10)); fx:burst{ kind = "brocken", pos = p, count = 5, area = v3(3, 1.5, 3), vel = v3(0, 0.6, -13), spread = 3.5, size = rand(0.012, 0.03), life = 2.2, gravity = 1.4, drag = 0.9, wind = 1, color = { 0.20, 0.17, 0.05, 1 } }; fx:burst{ kind = "staub", pos = p, count = 1, area = v3(4, 1, 4), vel = v3(0, 0.4, -9), spread = 2, size = 0.5, grow = 4, life = 1.6, drag = 1.2, color = { 0.6, 0.6, 0.55, 0.05 } }; wait(0.045) end end)
            end
            wait(0)
        end
        h.e:look(nil)
    end)
end
function TUN.sturz(o)
    local w = {}; for i, p in o.durch do w[i] = vek(p) end
    local hin = {}; for i, p in o.hinaus do hin[i] = vek(p) end
    himmel.regie{ was = "sturz", art = o.art, von = vek(o.von), durch = w, tief = vek(o.tief), hinaus = hin, v = o.v }
end
function TUN.kampf(o) himmel.regie{ was = "kampf", ort = vek(o.ort), radius = o.radius, dauer = o.dauer } end
function TUN.landung(o) himmel.regie{ was = "landung", ort = vek(o.ort), richtung = vek(o.richtung), blick = h.e, dauer = o.dauer } end
function TUN.musik(o) play_music(o.name, o.vol, o.weich) end
function TUN.schluss()
    setze("schluss"); h.gesperrt = true; store.klamm = { ort = "hoehle" }
    fade_to(0, 1.4); play_music(nil, 0, 1); world:load("hoehle")
end
local function ereignisse()
    for i, e in O.ereignis do
        if not getan[i] and s.s >= e.bei then getan[i] = true; if e.nur_neu ~= true or not P.weiter then go(TUN[e.was], e) end end
    end
end

-- ---------------------------------------------------------------- Inschriften
local function inschriften()
    naechste = nil
    if P.phase ~= "spiel" then return end
    for i, q in O.inschrift do local p = v3(q.ort[1], h.e.pos.y, q.ort[2]); if dist(p, h.e.pos) < 2.3 then naechste = q end end
    P.naechste, P.liest, P.steine = naechste, lesen ~= nil, O.inschrift
    if naechste and input:pressed("use") and not lesen then
        input:consume("use"); lesen = { q = naechste, t = 0 }; audio:play("quest", { vol = 0.5 }); h.e:look(v3(naechste.ort[1], h.e.pos.y + 1, naechste.ort[2]))
    elseif lesen and (lesen.t > 0.6 and (input:pressed("use") or input:pressed("dodge") or input:pressed("attack")) or dist(v3(lesen.q.ort[1], 0, lesen.q.ort[2]), h.e.pos) > 3.6) and not lesen.zu then lesen.zu = lesen.t; h.e:look(nil) end
    if lesen then lesen.t += time.real_dt; if lesen.zu and lesen.t - lesen.zu > 0.5 then lesen = nil end end
end
local function zeichne_schrift()
    if lesen then
        local a = clamp(lesen.t / 0.6, 0, 1) * (if lesen.zu then clamp(1 - (lesen.t - lesen.zu) / 0.5, 0, 1) else 1); local y = 700
        ui:gradient(0, y - 190, ui.width, 190, { 0, 0, 0, 0 }, { 0, 0, 0, 0.72 * a }, true); ui:rect(0, y, ui.width, 1080 - y, { 0, 0, 0, 0.72 * a })
        ui:rect(ui.width / 2 - 34, y - 34, 68, 1.5, { 0.86, 0.72, 0.46, 0.7 * a })
        for i, z in lesen.q.text do local b = a * clamp((lesen.t - 0.25 - i * 0.55) / 0.8, 0, 1); ui:text(ui.width / 2, y + 28 + (i - 1) * 54, z, { size = 34, color = { 0.93, 0.91, 0.85, b }, align = 0.5, spacing = 2.2, shadow = 0.8 }) end
    elseif naechste and not A.sperre then
        local x, y, da = ui:project(v3(naechste.ort[1], world:ground(naechste.ort[1], naechste.ort[2]) + 1.5, naechste.ort[2]))
        if da then local b = A.taste(x - 40, y, "use", 0.95); ui:text(x - 40 + b + 12, y, "Lesen", { size = 21, color = { 0.93, 0.92, 0.88, 0.95 }, shadow = 0.8 }) end
    end
end

-- ---------------------------------------------------------------- Der Vorhang aus Wasser
local function vorhang(dt)
    local p = h.e.pos; local d = p.z - O.vorhang
    if math.abs(d) < 1.6 then
        local v = world:water(p.x, p.z); if v then world:ripple(v3(p.x, v.y, p.z), 0.5, 0.7) end
        spritz -= dt
        if spritz < 0 and math.abs(d) < 0.8 then
            spritz = 0.03
            -- Das Wasser zerplatzt auf Schultern und Helm
            fx:burst{ kind = "gischt", pos = p + v3(rand(-0.3, 0.3), 1.75, rand(-0.15, 0.15)), count = 9, vel = v3(0, 1.2, 0), spread = 2.0, size = 0.014, grow = 2.5, life = 0.45, gravity = 9, color = { 0.85, 0.92, 1, 0.35 } }
        end
        if not P.nass then P.nass = true; audio:play("schritt_wasser", { pos = p, vol = 0.9 }); h.e:flinch(v3(0, -1.2, 0)) end
    elseif math.abs(d) > 3 then P.nass = false end
    -- Drinnen gewöhnen sich die Augen ans Dunkel, die Kamera rückt heran
    local i = clamp((O.vorhang - cam.pos.z) / 7, 0, 1)
    world.env.exposure = lerp(O.hell[1], O.hell[2], i)
    K.abstand = lerp(4.7, 2.9, clamp((O.vorhang + 7 - p.z) / 7, 0, 1)); K.seite = lerp(0.42, 0.22, i)
end

-- Wer läuft und die Kamera in Ruhe lässt, dem dreht sie sich langsam in die Richtung des Wegs
local ruhig = 0
local function fuehren(r)
    if math.abs(input.look_x) + math.abs(input.look_y) > 0.05 then ruhig = 0 else ruhig += r end
    if ruhig < 0.9 or not h.wohin then return end
    local w = yaw_to(h.e.pos, s:ort(math.min(s.s + lerp(6, 2.6, P.innen or 0), s.L[#s.L]))); local d = wrap(w - K.yaw)
    if math.abs(d) < 100 then K.yaw += d * (1 - math.exp(-lerp(0.7, 2.4, P.innen or 0) * clamp(ruhig - 0.9, 0, 1) * r)) end
end

-- ---------------------------------------------------------------- Titel, Anfang
local function auffahrt()
    setze("auffahrt"); h:szene(true); A.sperre = true
    fade_to(0, 0.8); h:neu(s:ort(O.anfang), 0); h:szene(true); h.e:teleport(s:ort(O.anfang), yaw_to(s:ort(O.anfang), s:ort(O.anfang + 4))); play_music("musik_klamm", 0.5, 3)
    go(function() wait(0.2); fade_to(1, 1.6); wait(3.0); A.name("Die Klamm", "Der Weg zur Quelle", 4.4) end)
    local a = O.auffahrt; local Z = h.e.pos
    K.moment(a.dauer, function(t)
        local k = smooth(t / a.dauer); local n = #a.ort; local x = k * (n - 1); local i = math.min(math.floor(x) + 1, n - 1); local f = x - i + 1
        local function kurve(T) local function q(j) return vek(T[clamp(j, 1, n)]) end; local A0, B, C, D = q(i - 1), q(i), q(i + 1), q(i + 2); return (B * 2 + (C - A0) * f + (A0 * 2 - B * 5 + C * 4 - D) * f * f + (B * 3 - A0 - C * 3 + D) * f * f * f) * 0.5 end
        return Z + kurve(a.ort), Z + kurve(a.blick), lerp(a.offen[1], a.offen[2], k), 0
    end, { schnitt = true, zurueck = 1.6, hinter = function() return h.e.yaw end, abbruch = function() return input:pressed("skip") and P.t > 1 end })
    A.sperre = nil; h:szene(false); setze("spiel"); A.hinweis("gehen", "Gehen", 5)
end
local function anfang()
    h = held.neu(world:find("held")); s = strecke.neu("werte/weg", h.e, { von = O.von, rand = 0.3 }); P.h, P.s = h, s
    held.WERTE.tempo.laufen = O.tempo       -- hier drängt nichts
    flug.wirkung = 1                        -- in der Höhle ist sie aus
    K.grenze, K.abstand = 1e6, 4.7; kern.radius = 1e6
    himmel.start{ gipfel = {}, voegel = O.himmel.voegel, schwarm = { vek(O.himmel.schwarm), O.himmel.weite, 9 } }
    for _, g in O.himmel.gipfel do himmel.fern{ vek(g), g[4], art = g.art or (if g[5] == 1 then "lindwurm" else "drache") } end
    h.e:teleport(s:ort(O.anfang), yaw_to(s:ort(O.anfang), s:ort(O.anfang + 4)))
end
-- Gleich an eine Stelle, zum Prüfen: hin(60) stellt den Helden 60 m hinter den Anfang
function hin(m, still)
    P.weiter = true; for i, e in O.ereignis do getan[i] = e.bei <= m end
    A.sperre = nil; if not still then h:neu(s:ort(m), 0) end; h.e:teleport(s:ort(m), yaw_to(s:ort(m), s:ort(m + 2))); s:suche(true); K.hinter(h.e, h.e.yaw); world.fade = 1; setze("spiel")
end
function tu(e) go(TUN[e.was], e) end
function spiel() return P end
_G.film = function() film = true; A.sperre = true; for _, n in { "held", "held_waffe" } do local e = world:find(n); if e then e.visible = false end end; if h then h.e.solid = false end; himmel.ende(); go(wanderung.start) end

function start()
    world.fade = 0
    if store.standbild then film = true; wanderung.start(true); return end
    anfang()
    if film then return end
    if store.klamm and store.klamm.ort == "strecke" then hin(store.klamm.s); return end
    setze("titel"); play_music("musik_titel", 0.6, 2); fade_to(1, 1.8)
end
local function pausieren(an) if an then P.pause = true; A.wahl = 1; audio:play("ui_auswahl") else P.pause = false; time.scale = 1 end end
function tick(dt)
    if film then wanderung.tick(dt); return end
    if not h then return end
    local r = time.real_dt; P.t += r
    if input:pressed("pause") and P.phase == "spiel" then pausieren(not P.pause) end
    if P.pause then time.scale = 0; return end
    himmel.laub = 1 - (P.innen or 0); himmel.tick(dt); klaenge(dt); W.update(dt); A.update(dt, h, false)
    if P.phase == "titel" then
        local t = P.t; local a = O.titel; cam.pos = vek(a.ort) + v3(math.sin(t * 0.07) * a.weg[1], math.sin(t * 0.11) * a.weg[2], math.cos(t * 0.05) * a.weg[3]); cam.target = vek(a.blick) + v3(math.sin(t * 0.05) * 1.2, 0, 0); cam.fov = a.offen; cam.aperture = 0; cam.see_through = 0
        return
    end
    if lesen and not lesen.zu then h.gesperrt = true else h.gesperrt = P.phase ~= "spiel" end
    h:lenken(dt, nil); kern.update(dt); s:halte(); vorhang(dt)
    if P.phase == "spiel" then ereignisse(); inschriften() end
    -- Wer steht, sieht sich nach dem Drachen um
    if not K.gelenkt() then
        fuehren(r); K.folge(h, nil, dt)
        local v = world:water(cam.pos.x, cam.pos.z); if v and cam.pos.y < v.y + 0.3 then cam.pos = v3(cam.pos.x, v.y + 0.3, cam.pos.z) end
    end
end
function draw()
    if film then wanderung.draw(); return end
    if not h then return end
    if P.phase == "titel" then
        local weiter = store.klamm and store.klamm.ort == "hoehle"
        local w = A.draw_titel("Die Klamm", "Ein Weg. Eine Quelle. Ein Wächter.", if weiter then { "Fortsetzen", "Neu beginnen", "Verlassen" } else { "Beginnen", "Verlassen" }, clamp((P.t - 0.6) / 1.6, 0, 1))
        if w and not weiter then w += 1 end
        if w == 1 then setze("schluss"); go(function() fade_to(0, 0.8); world:load("hoehle") end) elseif w == 2 then store.klamm = nil; store.kampf = nil; go(auffahrt) elseif w == 3 then world:quit() end
        return
    end
    A.draw(h, nil, false); A.draw_name(); zeichne_schrift()
    if P.pause then
        local w = A.draw_pause({ "Weiter", "Neu beginnen", "Verlassen" })
        if w == 1 then pausieren(false) elseif w == 2 then pausieren(false); store.klamm = nil; world:load("klamm") elseif w == 3 then world:quit() end
    end
end
