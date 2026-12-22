-- Der ganze Kampf von Titel bis Sieg. Eine Szene ruft nur dies auf:
--   local ablauf = require("ablauf")
--   function start() ablauf.start{ held = "held", orun = "orun", titel = true } end
--   function tick(dt) ablauf.tick(dt) end      function draw() ablauf.draw() end
-- Wahlfrei: titel = false (gleich am Eingang), eingang = v3(0, 0, 19), eingang_yaw = 0, sieg = function() … end (nach der letzten Szene)
-- Orun steht in der Szene bei (0, 0, -9) mit Blick nach +z, der Held kommt von +z.
local kern, W, K, A = require("kern"), require("wirkung"), require("kamera"), require("anzeige")
local held, orun, drache, story = require("held"), require("orun"), require("drache"), require("skald/story")
require("geist")
local M = { phase = "aus", t = 0, erfasst = true }
local mag, norm = vector.magnitude, vector.normalize
local h, b, d, O
local LINIE = 12.5          -- überschreitet der Held diesen Abstand zur Mitte, beginnt es
local ORT, BLICK = v3(0, 0, -9), 180

local function setze(p) M.phase, M.t = p, 0; emit("phase", { name = p }) end
local function merke(k, v) local s = store.kampf or {}; s[k] = v; store.kampf = s end
local function lies(k) return (store.kampf or {})[k] end
local function musik(n, v, f) if M.musik ~= n then M.musik = n; play_music(n, v or 0.7, f or 1.5) end end

-- Held an den Eingang, Orun auf die Knie, Arena leer
local function aufstellen()
    M.wechsel = nil
    stop(M.lauf or go(function() end)); W.zeit_normal(); time.scale = 1
    if d then d:weg() end
    b:szene(); b:gestalt(false); b.stufe, b.gewandelt, b.brennt, b.anzeigename = 1, false, false, orun.WERTE.name
    b.f.max, b.f.leben, b.f.gezeigt = orun.WERTE.leben, orun.WERTE.leben, orun.WERTE.leben; b.f.max_haltung, b.f.haltung, b.f.haltung_fest, b.f.verwundbar, b.f.unverwundbar = orun.WERTE.haltung, orun.WERTE.haltung, false, 1, 0
    b.e:teleport(ORT, BLICK); b.e.dissolve = 0; if b.waffe then b.waffe.dissolve = 0; b.waffe.visible = true end; b:warten(); b.e:look(nil)
    h:neu(O.eingang, O.eingang_yaw); K.hinter(h.e, O.eingang_yaw); K.weite = 0; M.erfasst = true
    A.boss_zeigen, A.sperre, A.zahl = false, nil, 0; h.im_kampf = false; kern.radius = 21
    audio:loop("herz", "herz", 0, 0.3); musik("musik_hoehle", 0.5, 1.5)
end
local function kampf(stufe)
    b:kaempfen(stufe); h.im_kampf = true; kern.radius = 17; A.boss_zeigen = true; A.sperre = nil; M.erfasst = true
    if stufe == 1 then M.anfang = time.now; M.schlucke = 0; merke("versuche", (lies("versuche") or 0) + 1) end
    -- Läuft der Übergang noch, wechselt die Musik von selbst auf seinem Schlussschlag. Wer die Szene abkürzt, bekommt sie sofort
    if not (stufe >= 3 and M.wechsel and M.wechsel > 11) then M.wechsel = nil; musik(if stufe >= 3 then "musik_orun2" else "musik_orun1", 0.75, 0.6) end
    setze("kampf")
end

-- ---------------------------------------------------------------- Auftritt
function M.auftritt()
    setze("szene")
    if not lies("gesehen") then
        A.sperre = true; h:szene(true); h.e:teleport(v3(0, 0, 7.5), 0); story.play("orun_auftritt"); merke("gesehen", true)
        h:szene(false); b.e:stop(0.4); K.hinter(h.e, 0)
    else
        -- Zweiter Versuch: er steht auf, während der Held kommt
        b.e:play("auftritt_kurz", { fade = 0.2 }); b.zustand = "szene"; b:grund(); wait(0.69)
        W.klang("glefe_schlag", b.e.pos, { range = 90 }); W.beben(0.7, b.e.pos); W.staub(b:vorn(1), 20, 0.36, 3); A.boss_zeigen = true; wait(0.75)
    end
    kampf(1)
    if (lies("versuche") or 0) <= 1 then go(function() wait(1); A.hinweis("dodge", "Ausweichen", 3.5); wait(9); A.hinweis("block", "Im letzten Moment blocken: Parade", 4.5) end) end
end
-- ---------------------------------------------------------------- Zweite Gestalt
function M.wandlung()
    setze("szene"); A.boss_zeigen = false; play_music("musik_orun_erhebt", 0.8, 0.5); M.musik = nil; M.wechsel = 0
    go(function() while M.wechsel and M.wechsel < 16.2 do M.wechsel += wait_real(0) end; if M.wechsel then M.wechsel = nil; musik("musik_orun2", 0.75, 0.05) end end)
    W.zeitlupe(0.22, 0.7, 0.8); h.f.unverwundbar = 60
    wait_real(1.0)
    local z = h.zustand; if z ~= "vollstrecken" then wait_for(function() return h.zustand == "frei" or h.zustand == "block" end, 2) end
    A.sperre = true; h:szene(true)
    -- Beide so stellen, dass die Einstellungen stimmen
    fade_to(0, 0.35); b.e:teleport(v3(0, 0, -4), 180); h.e:teleport(v3(1.6, 0, 9.8), 0); b.e:base("tot_knien"); d = d or drache.neu(); b.drache = d
    story.play("orun_erhebt")
    if not d:da() then d:herein() end
    b.brennt = true; b.e:stop(0.5); h:szene(false); h.f.unverwundbar = 1; h.f:heilen(60); h.ausdauer = h.max_ausdauer
    K.hinter(h.e, yaw_to(h.e.pos, b.e.pos)); merke("stufe2", true); kampf(3)
end
-- ---------------------------------------------------------------- Ende
function M.sieg()
    setze("szene"); A.boss_zeigen = false; play_music(nil, 0, 0.8); M.musik = nil; W.zeitlupe(0.18, 0.9, 0.9); h.f.unverwundbar = 99
    merke("dauer", time.now - (M.anfang or 0)); merke("gewonnen", true); store.gewonnen = true
    wait_real(1.3); A.sperre = true
    fade_to(0, 0.3); h:szene(true); b.e:teleport(v3(0, 0, -3), 180); h.e:teleport(v3(0.4, 0, 2.4), 0); b.zustand = "szene"
    story.play("orun_sieg"); b.brennt = false; b.e:base("tot_knien"); b.e.dissolve = 1; if b.waffe then b.waffe.visible = false end
    h:szene(false); K.hinter(h.e, 0); h.im_kampf = false; M.erfasst = false; A.sperre = nil; W.klang("sieg"); musik("musik_sieg", 0.7, 1)
    A.meldung("Die Quelle atmet", "Orun ruht", 6.5, { 0.88, 0.78, 0.55 }); setze("frei"); emit("kampf_gewonnen", {})
    if O.sieg then O.sieg() end
end
function M.tod()
    setze("tod"); b.f.stumm = true; A.boss_zeigen = true; play_music(nil, 0, 2); M.musik = nil; audio:loop("herz", "herz", 0, 0.3)
    merke("tode", (lies("tode") or 0) + 1); merke("rest", b.f.leben / b.f.max + (if b.stufe <= 2 then 1 else 0)); merke("dauer", time.now - (M.anfang or 0))
    W.zeitlupe(0.35, 0.5, 0.6); wait_real(1.2); A.meldung("Gefallen", nil, 4.2, { 0.66, 0.16, 0.12 }); A.sperre = true
    wait_real(0.9); M.weiter = false; local t = 0
    while t < 2.4 and not M.weiter do t += wait_real(0); if input:pressed("use") or input:pressed("jump") or input:pressed("attack") then M.weiter = true end end
    -- Sich selbst darf aufstellen() nicht anhalten, sonst bleibt das Bild schwarz
    fade_to(0, 0.35); A.melde = nil; M.lauf = nil; aufstellen(); setze("eingang"); fade_to(1, 0.45)
end

-- ---------------------------------------------------------------- Szenen: was zu den Einstellungen gehört
local function clip(n, o) b.clip = nil; b.act = nil; b.flag = {}; b.tempo = 1; b.e:play(n, { fade = (o or {}).fade or 0, hold = true, start = (o or {}).start or 0 }) end
local function haken()
    story.hook("steh_auf", function() b.zustand = "szene"; clip("auftritt", { fade = 0.05 }); b:grund() end)
    story.hook("name_waechter", function() wait(0.6); A.name("Orun", "Wächter der Quelle", 3.6); W.klang("boss_name") end)
    story.hook("scheintod", function() world.fade = 0; clip("scheintod"); go(function() fade_to(1, 0.4) end) end)
    story.hook("erhebe_dich", function() clip("erheben"); b.stufe = 3; wait(1.5); d:herein() end)
    story.hook("drache_kommt", function() wait(0.5); if d.d then d.d:bruelle(2.6) end end)
    story.hook("name_stimme", function() wait(0.5); A.name("Orun", "Stimme des Drachen", 3.2); W.klang("boss_name") end)
    story.hook("letzter_atem", function() world.fade = 0; clip("z_tod"); go(function() fade_to(1, 0.4) end) end)
    story.hook("schwert_senken", function() h.e:play("senken", { fade = 0.3, hold = true }) end)
    story.hook("vergehen", function()
        b.brennt = false; if d then d:fort(true) end; local t = 0; W.klang("orun_tod", b.e.pos, { range = 90 })
        while t < 3.2 do t += time.dt; b.e.dissolve = clamp(t / 3, 0, 1); if b.waffe then b.waffe.dissolve = clamp(t / 3, 0, 1) end
            for _ = 1, 5 do fx:burst{ kind = "glut", pos = b.e.pos + v3(rand(-0.9, 0.9), rand(0.1, 2.6), rand(-0.9, 0.9)), count = 1, vel = UP * 1.6, spread = 0.7, size = 0.018, life = 2.4, gravity = -0.6, wind = 0.6, color = { 1.6, 8, 5, 1 } } end
            wait(0) end
    end)
    -- Zeichen der großen Bewegungen
    on("anim", function(ev)
        if ev.who ~= b.e or b.zustand ~= "szene" then return end
        local n, p = ev.name, b.e.pos
        if n == "augen" then W.klang("orun_atem", p); W.licht(b.e:bone("head") + dir_of(b.e.yaw) * 1.1 - UP * 0.4, { 0.4, 1, 0.7 }, 5, 2.0, 6)
        elseif n == "schritt" then W.klang("orun_schritt", p); W.beben(0.35, p); W.staub(p, 10, 0.3, 2)
        elseif n == "stampfen" and not M.kurz then local s = b:spitze(); W.klang("glefe_schlag", s, { range = 100 }); W.beben(0.9, s); W.ring(s, 0.4, 7, 0.8, { 1.6, 2.6, 2.1, 0.6 }, 0.7); W.staub(s, 26, 0.36, 3.4); W.steine(s, 12, 4)
        elseif n == "zuck" or n == "zucken" then W.knistern(b.e:bone("hand_l"), b.e:bone("chest"), 1.6); W.licht(p + UP * 1.5, { 0.5, 1, 0.8 }, 90, 0.2, 14); W.klang("blitz_ladung", p)
        elseif n == "klaue" then b.krallt = true; b:gestalt(true); W.klang("maske_bricht", p); W.blitz(p + dir_of(b.e.yaw + 90) * 1.1, 0.7)
        elseif n == "steigen" then W.klang("erhebt_sich", p, { range = 120 }); b.brennt = true; b.krallt = false; go(function() local t = 0; while t < 1.9 do t += time.dt; W.rauch(p + UP * rand(0.4, 2.6), 3); if rand() < time.dt * 9 then local r = dir_of(rand(0, 360)); W.knistern(p + UP * rand(0.5, 3), p + r * rand(1.5, 3.5), 2.4) end; W.beben(0.08); wait(0) end end)
        elseif n == "aufschlag" then local s = b:spitze(); W.einschlag(s, 1.8, true); W.klang("glefe_schlag", s, { pitch = 0.8, range = 110 }); W.blitz(s, 1.2); W.ring(s, 0.5, 14, 0.9, { 3, 11, 7, 1 }, 1.6)
        elseif n == "schrei" then W.klang("orun_bruellen", p, { range = 140 }); W.beben(1.3); W.glut(p + UP * 2.6, 120, 7); W.blitzweiss = 0.3
        elseif n == "knie" then W.klang("orun_schritt", p, { pitch = 0.7 }); W.beben(0.7, p); W.staub(p, 24, 0.36, 2.8) end
    end)
end
-- ---------------------------------------------------------------- Kamera in großen Augenblicken
local function blickfang()
    on("vollstreckung", function(ev) go(function()
        A.sperre = true; local e, z = h.e, ev.ziel.e; local s = if rand() < 0.5 then 1 else -1; local r = dir_of(e.yaw); local q = dir_of(e.yaw + 90) * s
        K.moment(3.05, function(t)
            -- Tief neben dem Helden, dreht sich mit dem Stich herum und fällt beim Herausreißen zurück
            local k = smooth(t / 1.5); local w = smooth((t - 1.75) / 0.6); local m = e.pos + r * 0.9 + UP * 1.55
            local p = m + q * lerp(lerp(2.7, 2.6, k), 3.7, w) - r * lerp(lerp(1.6, 0.4, k), 1.9, w) + UP * lerp(lerp(-0.7, 0.1, k), -0.5, w)
            return p, m + UP * lerp(lerp(0.15, 0.05, k), 0.1, w), lerp(lerp(48, 44, k), 52, w), s * lerp(0, -4, k) * (1 - w)
        end, { schnitt = true, zurueck = 0.8, blende = 0.5, hinter = function() return h.e.yaw end, abbruch = function() return h.zustand ~= "vollstrecken" end })
        A.sperre = nil
    end) end)
    -- Im Griff: von der Seite, dicht an beiden, damit man die Faust und den Hängenden sieht
    on("gegriffen", function(ev) if ev.f ~= h.f then return end; go(function()
        wait(0); local e = b.e; local s = if rand() < 0.5 then 1 else -1; local r, q = dir_of(e.yaw), dir_of(e.yaw + 90) * s
        K.moment(3.5, function(t) local k = smooth(t / 1.8); return e.pos + r * lerp(2.6, 3.2, k) + q * lerp(4.6, 3.8, k) + UP * lerp(1.3, 1.0, k), e.pos + r * 1.1 + UP * 2.5, lerp(52, 46, k), s * 2 * k end, { ein = 0.35, zurueck = 0.6, hinter = function() return yaw_to(h.e.pos, e.pos) end, abbruch = function() return not b.hat end })
    end) end)
    on("orun_wende", function() go(function()
        if h.f:tot() then return end
        local e = b.e; local r = dir_of(yaw_to(e.pos, h.e.pos)); local q = dir_of(yaw_to(e.pos, h.e.pos) + 90)
        h.f.unverwundbar = 3.4; h.gesperrt = true
        K.moment(3.1, function(t) local k = smooth(t / 3.1); return e.pos + r * lerp(3.2, 4.0, k) + q * lerp(-4.0, -5.0, k) + UP * lerp(1.1, 0.6, k), e.pos + UP * lerp(2.0, 2.9, smooth(t / 2)), lerp(42, 52, k), 0 end, { zurueck = 0.9, hinter = function() return yaw_to(h.e.pos, e.pos) end, abbruch = function() return h.f:tot() end })
        h.gesperrt = false
    end) end)
    on("orun_faellt", function() if h.f:tot() then return end; local e = b.e; go(function()
        local r, q = dir_of(yaw_to(e.pos, h.e.pos)), dir_of(yaw_to(e.pos, h.e.pos) + 90)
        K.moment(1.6, function(t) local k = smooth(t / 1.6); return e.pos + r * 4.8 + q * lerp(2.6, 1.6, k) + UP * 1.1, e.pos + UP * lerp(2.4, 1.8, k), lerp(40, 34, k), 0 end, { schnitt = true })
    end) end)
end

-- ---------------------------------------------------------------- Von der Szene gerufen
function M.start(o)
    O = o or {}; O.eingang = O.eingang or v3(0, 0, 19); O.eingang_yaw = O.eingang_yaw or 0
    h = held.neu(world:find(O.held or "held")); b = orun.neu(world:find(O.orun or "orun"), h, nil); M.h, M.b = h, b
    haken(); blickfang(); aufstellen()
    on("treffer", function(ev) if ev.f == b.f then A.schaden(ev.menge) end end)
    on("gefallen", function(ev) if ev.f == h.f and M.phase ~= "tod" then M.lauf = go(M.tod) end end)
    on("orun_faellt", function(ev) if h.f:tot() then return end; M.lauf = go(if ev.stufe <= 2 then M.wandlung else M.sieg) end)
    on("geheilt", function() M.schlucke = (M.schlucke or 0) + 1 end)
    on("orun_nova", function() A.meldung2 = true; go(function() wait(0.6); A.tipp = { k = "sprint", s = "In den goldenen Kreis", t = 0, d = 3.4 } end) end)
    if O.titel and not store.titel_aus then setze("titel"); musik("musik_titel", 0.6, 1); K.titel = 0 else setze("eingang") end
end
-- Direkt in einen Abschnitt, zum Prüfen: ablauf.springe(1 | 2 | 3 | 4)
function M.springe(s)
    aufstellen(); h.e:teleport(v3(0, 0, 5), 0); b.e:teleport(v3(0, 0, -4), 180); K.hinter(h.e, 0)
    if s >= 3 then d = d or drache.neu(); b.drache = d; d:herein() end
    kampf(if s == 4 then 3 else s)
    if s == 2 then b.brennt = true; b.feuer = 1; b.f.leben = b.f.max * 0.54 elseif s == 4 then b.stufe = 4; b.f.leben = b.f.max * 0.3 end
end
function M.pausieren(an) if an then M.pause = true; A.wahl = 1; M.alt = time.scale; audio:play("ui_auswahl") else M.pause = false; time.scale = 1 end end
function M.tick(dt)
    local r = time.real_dt; M.t += r
    if input:pressed("pause") and not story.active and M.phase ~= "titel" and M.phase ~= "tod" then M.pausieren(not M.pause) end
    if M.pause then time.scale = 0; return end
    if M.phase == "titel" then
        -- Langsamer Blick in die Arena, bis jemand beginnt
        K.titel += r; local w = math.rad(24 + 10 * math.sin(K.titel * 0.05)); cam.pos = v3(math.sin(w) * 9 + 1.5, 1.25, math.cos(w) * 9 - 2); cam.target = v3(-0.4, 2.5, -9); cam.fov = 40; cam.see_through = 0; story.update(r); W.update(dt); W.fuehrung(h.e, b.e, 0.6); return
    end
    if M.phase == "eingang" and mag(flat(h.e.pos)) < LINIE then M.lauf = go(M.auftritt) end
    if input:pressed("lock") and M.phase == "kampf" then M.erfasst = not M.erfasst; audio:play("ui_auswahl", { vol = 0.5 }) end
    local ziel = if M.phase == "kampf" and M.erfasst and not b.f:tot() then b.f else nil
    if story.active or M.phase == "szene" and h.zustand == "szene" then h.gesperrt = true; h:lenken(dt, nil); h.gesperrt = false else h:lenken(dt, ziel) end
    b:lenken(dt); kern.update(dt)
    if h.zustand ~= "gegriffen" and not story.active then kern.halten(h.e) end
    -- Am Rand schlägt Jadefeuer hoch: hier geht es nicht hinaus
    if M.phase == "kampf" then local p = flat(h.e.pos); local l = mag(p); if l > 14.8 then local w = yaw_to(v3(), p); for _ = 1, 2 do local x = dir_of(w + rand(-22, 22)) * 17.7; fx:burst{ kind = "flamme", pos = x + UP * 0.1, count = 1, area = v3(0.2, 0.05, 0.2), vel = UP * 1.6, spread = 0.3, size = 0.5, grow = 0.6, life = 0.7, color = { 0.5, 3.0, 1.7, 0.9 * clamp((l - 14.8) / 1.6, 0, 1) } } end end end
    W.update(dt); drache.update(dt); story.update(r); W.fuehrung(h.e, b.e, 1 - clamp(b.e.dissolve or 0, 0, 1))
    K.weite = b.weite or 0
    if not story.active then K.folge(h, ziel, dt) end
    A.update(dt, h, h.im_kampf)
    -- Herzschlag, wenn es knapp wird
    local arm = M.phase == "kampf" and h.f.leben < 30 and not h.f:tot(); if arm ~= M.herz then M.herz = arm; audio:loop("herz", "herz", if arm then 0.8 else 0, 0.5) end
end
function M.draw()
    if M.phase == "titel" then
        local w = A.draw_titel("Orun", "Wächter der Quelle", { if lies("versuche") then "Weiter" else "Beginnen", "Verlassen" }, clamp(M.t / 1.6, 0, 1))
        if w == 1 then A.sperre = true; go(function() setze("weg"); fade_to(0, 0.5); aufstellen(); setze("eingang"); fade_to(1, 0.8); A.hinweis("sprint", "Rennen", 3) end) elseif w == 2 then world:quit() end
        return
    end
    if M.phase == "weg" then return end
    if not story.active then W.draw(h.f.leben / h.f.max) end
    A.draw(h, b, M.erfasst and M.phase == "kampf"); story.draw(); A.draw_name()
    if M.pause then
        local w = A.draw_pause({ "Weiter", "Neu beginnen", "Verlassen" })
        if w == 1 then M.pausieren(false) elseif w == 2 then M.pausieren(false); if M.lauf then stop(M.lauf) end; M.lauf = go(function() fade_to(0, 0.3); M.lauf = nil; aufstellen(); setze("eingang"); fade_to(1, 0.4) end) elseif w == 3 then world:quit() end
    end
end
return M
