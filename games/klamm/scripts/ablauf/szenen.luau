-- Der Ablauf, Szenen: Auftritt, zweite Gestalt, Sieg und Tod.
local M = require("ablauf/stand")
local W, K, A = require("wirkung"), require("kamera"), require("anzeige")
local drache, story = require("drache"), require("skald/story")

-- Der Held geht weiter bis zu diesem Punkt, während die Kamera an ihm vorbeizieht. Der erste Schnitt zeigt ihn nicht,
-- da steht er dann genau
local function geh_hin(h, ziel, s)
    local t = 0
    while t < s do
        t += wait(0)
        local weg = flat(ziel - h.e.pos)
        local r = vector.magnitude(weg)
        h.e.vel = if r > 0.15 then weg / r * math.min(2.4, r * 3) else v3()
    end
    h.e.vel = v3()
    h.e:teleport(ziel, 0)
end

-- Beim ersten Mal die ganze Szene, danach nur ein kurzes Aufstehen
function M.auftritt()
    local h, b = M.h, M.b
    M.setze("szene")
    if not M.lies("gesehen") then
        A.sperre = true
        h:szene(true)
        go(geh_hin, h, v3(0, 0, 7.5), 3.4)
        story.play("orun_auftritt")
        M.merke("gesehen", true)
        h:szene(false)
        b.e:stop(0.4)
        K.dahinter(h.e, 0, 1.2)
    else
        -- Zweiter Versuch: er steht auf, während der Held kommt
        b.e:play("auftritt_kurz", { fade = 0.2 })
        b.zustand = "szene"
        b:grund()
        wait(0.69)
        W.klang("glefe_schlag", b.e.pos, { range = 90 })
        W.beben(0.7, b.e.pos)
        W.staub(b:vorn(1), 20, 0.36, 3)
        A.boss_zeigen = true
        wait(0.75)
    end
    M.kampf(1)
    if (M.lies("versuche") or 0) <= 1 then
        go(function()
            wait(1)
            A.hinweis("dodge", tr("hinweis.ausweichen"), 3.5)
            wait(9)
            A.hinweis("block", "Im letzten Moment blocken: Parade", 4.5)
        end)
    end
end

-- Zweite Gestalt: Orun fällt, der Drache kommt, der Kampf geht weiter
function M.wandlung()
    local h, b = M.h, M.b
    M.setze("szene")
    A.boss_zeigen = false
    play_music("musik_orun_erhebt", 0.8, 0.5)
    M.stueck = nil
    M.wechsel = 0
    go(function()
        while M.wechsel and M.wechsel < 16.2 do
            M.wechsel += wait_real(0)
        end
        if M.wechsel then
            M.wechsel = nil
            M.musik("musik_orun2", 0.75, 0.05)
        end
    end)
    W.zeitlupe(0.22, 0.7, 0.8)
    h.f.unverwundbar = 60
    wait_real(1.0)
    local z = h.zustand
    if z ~= "vollstrecken" then wait_for(function() return h.zustand == "frei" or h.zustand == "block" end, 2) end
    A.sperre = true
    h:szene(true)
    -- Das Licht verlässt ihn. Dahinter beide so stellen, dass die Einstellungen stimmen
    W.im_licht(b.e.pos, function()
        b.e:teleport(v3(0, 0, -4), 180)
        h.e:teleport(v3(1.6, 0, 9.8), 0)
        b.e:base("tot_knien")
    end)
    M.d = M.d or drache.neu()
    b.drache = M.d
    story.play("orun_erhebt")
    if not M.d:da() then M.d:herein() end
    b.brennt = true
    b.e:stop(0.5)
    h:szene(false)
    h.f.unverwundbar = 1
    h.f:heilen(60)
    h.ausdauer = h.max_ausdauer
    K.dahinter(h.e, yaw_to(h.e.pos, b.e.pos), 1.1)
    M.merke("stufe2", true)
    M.kampf(3)
end

-- Orun vergeht, die Arena ist frei
function M.sieg()
    local h, b = M.h, M.b
    M.setze("szene")
    A.boss_zeigen = false
    play_music(nil, 0, 0.8)
    M.stueck = nil
    W.zeitlupe(0.18, 0.9, 0.9)
    h.f.unverwundbar = 99
    M.merke("dauer", time.now - (M.anfang or 0))
    M.merke("gewonnen", true)
    store.gewonnen = true
    wait_real(1.3)
    A.sperre = true
    h:szene(true)
    W.im_licht(b.e.pos, function()
        b.e:teleport(v3(0, 0, -3), 180)
        h.e:teleport(v3(0.4, 0, 2.4), 0)
        b.zustand = "szene"
    end)
    story.play("orun_sieg")
    b.brennt = false
    b.e:base("tot_knien")
    b.e.dissolve = 1
    if b.waffe then b.waffe.visible = false end
    h:szene(false)
    K.dahinter(h.e, 0, 2.4)
    h.im_kampf = false
    M.erfasst = false
    A.sperre = nil
    W.klang("sieg")
    M.musik("musik_sieg", 0.7, 1)
    A.meldung(tr("meldung.quelle"), tr("meldung.ruht"), 6.5, { 0.88, 0.78, 0.55 })
    M.setze("frei")
    emit("kampf_gewonnen", {})
    if M.O.sieg then M.O.sieg() end
end

-- Der Held fällt und steht am Eingang wieder auf
function M.tod()
    local b = M.b
    M.setze("tod")
    b.f.stumm = true
    A.boss_zeigen = true
    play_music(nil, 0, 2)
    M.stueck = nil
    audio:loop("herz", "herz", 0, 0.3)
    M.merke("tode", (M.lies("tode") or 0) + 1)
    M.merke("rest", b.f.leben / b.f.max + (if b.stufe <= 2 then 1 else 0))
    M.merke("dauer", time.now - (M.anfang or 0))
    W.zeitlupe(0.35, 0.5, 0.6)
    wait_real(1.2)
    A.meldung(tr("meldung.gefallen"), nil, 4.2, { 0.66, 0.16, 0.12 })
    A.sperre = true
    wait_real(0.9)
    M.weiter = false
    local t = 0
    while t < 2.4 and not M.weiter do
        t += wait_real(0)
        if input:pressed("use") or input:pressed("jump") or input:pressed("attack") then M.weiter = true end
    end
    -- Sich selbst darf aufstellen() nicht anhalten, sonst bleibt das Bild schwarz
    fade_to(0, 0.35)
    A.melde = nil
    M.lauf = nil
    M.aufstellen()
    M.setze("eingang")
    fade_to(1, 0.45)
end
