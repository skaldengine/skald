-- Der Ablauf, Aufstellung: alles an den Anfang, der Kampf beginnt, oder gleich in einen Abschnitt.
local M = require("ablauf/stand")
local kern, W, K, A = require("kern"), require("wirkung"), require("kamera"), require("anzeige")
local orun, drache = require("orun"), require("drache")
local ORT, BLICK = v3(0, 0, -9), 180

-- Held an den Eingang, Orun auf die Knie, Arena leer
function M.aufstellen()
    local h, b = M.h, M.b
    M.wechsel = nil
    stop(M.lauf or go(function() end))
    W.zeit_normal()
    time.scale = 1
    if M.d then M.d:weg() end
    b:szene()
    b:gestalt(false)
    b.stufe, b.gewandelt, b.brennt, b.anzeigename = 1, false, false, orun.WERTE.name
    b.f.max, b.f.leben, b.f.gezeigt = orun.WERTE.leben, orun.WERTE.leben, orun.WERTE.leben
    b.f.max_haltung, b.f.haltung, b.f.haltung_fest, b.f.verwundbar, b.f.unverwundbar =
        orun.WERTE.haltung, orun.WERTE.haltung, false, 1, 0
    b.e:teleport(ORT, BLICK)
    b.e.dissolve = 0
    if b.waffe then
        b.waffe.dissolve = 0
        b.waffe.visible = true
    end
    b:warten()
    b.e:look(nil)
    if M.O.ankunft then -- er läuft gerade aus der Szene davor herein: nichts anfassen, was man sieht
        M.O.ankunft = nil
    else
        h:neu(M.O.eingang, M.O.eingang_yaw)
        K.hinter(h.e, M.O.eingang_yaw)
    end
    K.weite = 0
    M.erfasst = true
    A.boss_zeigen, A.sperre, A.zahl = false, nil, 0
    h.im_kampf = false
    kern.radius = 21
    audio:loop("herz", "herz", 0, 0.3)
    M.musik("musik_hoehle", 0.5, 1.5)
end

function M.kampf(stufe)
    local h, b = M.h, M.b
    b:kaempfen(stufe)
    h.im_kampf = true
    kern.radius = 17
    A.boss_zeigen = true
    A.sperre = nil
    M.erfasst = true
    if stufe == 1 then
        M.anfang = time.now
        M.merke("versuche", (M.lies("versuche") or 0) + 1)
    end
    -- Läuft der Übergang noch, wechselt die Musik von selbst auf seinem Schlussschlag. Wer die Szene abkürzt, bekommt
    -- sie sofort
    if not (stufe >= 3 and M.wechsel and M.wechsel > 11) then
        M.wechsel = nil
        M.musik(if stufe >= 3 then "musik_orun2" else "musik_orun1", 0.75, 0.6)
    end
    M.setze("kampf")
end

-- Direkt in einen Abschnitt, zum Prüfen: ablauf.springe(1 | 2 | 3 | 4)
function M.springe(s)
    local h, b = M.h, M.b
    M.aufstellen()
    h.e:teleport(v3(0, 0, 5), 0)
    b.e:teleport(v3(0, 0, -4), 180)
    K.hinter(h.e, 0)
    if s >= 3 then
        M.d = M.d or drache.neu()
        b.drache = M.d
        M.d:herein()
    end
    M.kampf(if s == 4 then 3 else s)
    if s == 2 then
        b.brennt = true
        b.feuer = 1
        b.f.leben = b.f.max * 0.54
    elseif s == 4 then
        b.stufe = 4
        b.f.leben = b.f.max * 0.3
    end
end
