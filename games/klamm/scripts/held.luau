-- Der Held in den Händen des Spielers. Alle Zahlen in werte/held.toml, alle Bewegungen in anims/held.toml.
--   local held = require("held"); local h = held.neu(world:find("held")); function tick(dt) h:lenken(dt, ziel) end
-- ziel ist der anvisierte Gegner (Kämpfer aus kern) oder nil. h.gesperrt = true nimmt dem Spieler die Steuerung.
-- Die Teile liegen im Ordner held/.
local kern = require("kern")
local B = require("held/basis")
local WERTE = B.WERTE
local M = { WERTE = WERTE }

-- Jeder Teil bringt seine Methoden mit
local H = {}
H.__index = H
local TEILE = {
    require("held/zustand"),
    require("held/angriff"),
    require("held/taten"),
    require("held/einstecken"),
    require("held/zeichen"),
    require("held/eingabe"),
    require("held/lenken"),
}
for _, teil in TEILE do
    for name, f in teil do
        H[name] = f
    end
end

function M.neu(e)
    local f = kern.neu(e, { leben = WERTE.leben, haltung = 100, team = "held" })
    f.haltung_fest = true
    local h = setmetatable({
        WERTE = WERTE,
        e = e,
        f = f,
        ausdauer = WERTE.ausdauer,
        max_ausdauer = WERTE.ausdauer,
        fokus = 0,
        max_fokus = WERTE.fokus,
        flaschen = WERTE.flaschen,
        zustand = "frei",
        t = 0,
        merk = nil,
        merk_t = 0,
        kette = 0,
        kette_t = 0,
        warte = 0,
        weg = false,
        frei = false,
        konter = 0,
        blockt = 0,
        luft_t = 0,
        drehrate = 0,
        im_kampf = false,
        gewohnheit = {},
        tod_t = 0,
    }, H)
    f.abwehr = function(_, act, von, ort, r) return h:abwehren(act, von, ort, r) end
    f.zeichen = function(_, n, w) h:zeichen(n, w) end
    f.fertig = function(_, c) h:fertig(c) end
    on("treffer", function(ev)
        if ev.f == f then
            h:getroffen(ev)
        elseif ev.von == f and ev.act.name ~= "geist" then
            h:fokus_plus(if ev.act.stark then WERTE.fokus_regeln.schwer else WERTE.fokus_regeln.leicht)
        end
    end)
    on("gefallen", function(ev)
        if ev.f == f then h:sterben() end
    end)
    M.h = h
    return h
end

-- Alles auf Anfang, für einen neuen Versuch
function H:neu(p, yaw)
    local e, f = self.e, self.f
    self:loese(0)
    e:teleport(p, yaw)
    e.solid, e.hurtable, e.frozen = true, true, false
    f.leben, f.gezeigt, f.unverwundbar = f.max, f.max, 0
    self.ausdauer, self.fokus, self.flaschen = self.max_ausdauer, 0, WERTE.flaschen
    self.konter, self.merk, self.kette, self.gewohnheit = 0, nil, 0, {}
    self.gesperrt, self.gesperrt_bis = false, nil
    self.fliegt, self.haelt, self.im_kampf = false, false, false
end

-- Für Szenen: Steuerung abgeben und wieder nehmen
function H:szene(an)
    if an then
        self:loese(0.2)
        self.zustand = "szene"
        self.e.vel = v3()
    else
        self:loese(0.25)
    end
end

return M
