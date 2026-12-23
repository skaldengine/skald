-- Held, Angriff: Kette, schwerer Schlag, Sprunghieb, Geisterschlag und Vollstreckung.
local B = require("held/basis")
local WERTE = B.WERTE
local E, A, T = B.WERTE.eingabe, B.WERTE.abwehr, B.WERTE.tempo
local H = {}

local WEG = {
    hieb1 = 0.68,
    hieb2 = 0.61,
    hieb3 = 0.80,
    hieb3b = 1.03,
    hieb4 = 1.15,
    hieb5 = 1.13,
    schwer = 1.20,
    schwer_voll = 2.09,
    lauf_hieb = 2.36,
    geist = 0.71,
}

-- Ausfallschritt so lang, dass die Klinge sitzt
function H:weite(ziel, weg, ab)
    if not ziel then return 1 end
    local d = dist(self.e.pos, ziel.e.pos)
    if d > weg * 1.7 + ab + 1.2 then return 1 end
    return clamp((d - ab) / weg, 0.25, 1.55)
end

function H:hieb(name, zustand, o)
    o = o or {}
    local w = WERTE.hiebe[name]
    self:zahle(w.ausdauer or 0)
    self:merke("hieb")
    local act = {
        name = name,
        schaden = w.schaden * (o.faktor or 1),
        haltung = w.haltung * (o.faktor or 1),
        stark = w.stark,
        radius = 0.17,
    }
    if self.konter > 0 then
        act.schaden *= A.konter
        act.konter = true
        self.konter = 0
    end
    self:setze(zustand or "hieb", name, {
        act = act,
        dreh = T.wenden_ziel,
        fade = o.fade or 0.07,
        start = o.start,
        tempo = o.tempo,
        weite = self:weite(self.ziel, WEG[name] or 1, if name == "hieb4" then 1.75 else 1.5),
    })
    self.hiebnr = (self.hiebnr or 0) + 1
end

function H:leichter()
    if not self:kann() then return false end
    if self.zustand == "luft" then return self:sprunghieb() end
    if self.rennt and self.tempo_jetzt > 5.4 then
        self.kette = 0
        self:hieb("lauf_hieb")
        return true
    end
    local k = self.kette
    local spaet = self.zustand == "frei" and self.kette_t > 0.16
    if k == 2 and spaet and self.kette_t < E.kette + 0.25 then
        self.kette = 3
        self:hieb("hieb3b")
        return true
    end
    if self.kette_t > E.kette or k >= 5 then k = 0 end
    self.kette = k + 1
    self:hieb("hieb" .. self.kette, nil, { fade = if k == 0 then 0.09 else 0.05 })
    return true
end

function H:sprunghieb()
    if self.sprung_schlug then return false end
    self.sprung_schlug = true
    self:hieb("sprung_hieb", "luft")
    self.zustand = "luft"
    self.schlagt = true
    -- Der Schlag zieht nach unten, damit Klinge und Füße zusammen ankommen
    self.e.jump = math.min(self.e.jump, -2.2)
    return true
end

function H:laden()
    if not self:kann() then return false end
    self.kette = 0
    self:zahle(4)
    self:setze("laden", "laden", { dreh = 420, fade = 0.12 })
    self.stufe = 0
    return true
end

function H:entladen()
    local s = self.stufe
    if s >= 2 then
        self:hieb("schwer_voll", "schwer", { fade = 0.04 })
    else
        self:hieb("schwer", "schwer", { fade = 0.05, faktor = if s == 1 then WERTE.laden.stufe1 else 1 })
    end
    self.kette = 0
end

function H:geist()
    if self.fokus < WERTE.fokus_regeln.geist then return false end
    self.fokus -= WERTE.fokus_regeln.geist
    self:hieb("geist", "geist", { fade = 0.12 })
    self.act.schaden = nil
    self.f.unverwundbar = 1.15
    self.kette = 0
    emit("geist_beginnt", { h = self })
    return true
end

-- Vor einem knienden Riesen: Vollstreckung
function H:vollstrecken(ziel)
    self.gesperrt_bis = time.now + 3.0
    self:setze("vollstrecken", "vollstreckung", { fade = 0.12 })
    self.f.unverwundbar = 4
    self.kette = 0
    emit("vollstreckung", { h = self, ziel = ziel })
    -- Von dort, wo er steht, in den Stich. Reicht das nicht, steht er gleich davor
    local paar = { fade = 0.12, hold = "b" }
    if not world:pair("vollstreckung", self.e, ziel.e, paar) then
        self.e:teleport(ziel.e.pos + dir_of(ziel.e.yaw) * 2.45, wrap(ziel.e.yaw + 180))
        world:pair("vollstreckung", self.e, ziel.e, paar)
    end
end

return H
