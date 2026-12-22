-- Orun, Einstecken: Treffer, Paraden, Taumeln, gebrochene Haltung, Vollstreckung und Fall.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local WERTE = O.WERTE
local boden = O.boden
local B = {}

function B:getroffen(ev)
    local a, r = ev.act, ev.richtung
    local stark = a.stark
    self.seit = 0
    W.treffer(ev.ort, r, stark)
    W.klang("treffer_ruestung", ev.ort)
    W.halt(if a.name == "geist" then 0.12 elseif stark then 0.085 else 0.045)
    W.beben(if stark then 0.34 else 0.16)
    self.e:flinch(r * (if stark then 5 else 2.2))
    if rand() < (if stark then 0.5 else 0.12) then W.klang("orun_schmerz", self.e.pos, { vol = 0.8, range = 60 }) end
    if
        a.name == "geist"
        and self.zustand ~= "opfer"
        and self.zustand ~= "bruch"
        and self.zustand ~= "nova"
        and self.zustand ~= "wende"
        and not self.f:tot()
        and self.f.haltung > 0
    then
        self:taumeln()
    end
end

function B:traf(ev) self.traf_t = self.uhr end

function B:pariert(ev)
    self.f.haltung = math.max(0, self.f.haltung - (if ev.act.art == "schwer" then 32 else 42))
    self.seit = 0
    self.e:flinch(-dir_of(self.e.yaw) * 7)
    if self.f.haltung <= 0 then
        self:brechen()
    elseif ev.act.name == self.letzter and (ev.act.art == "umwerfen" or ev.act.name == "z_kralle") then
        self:taumeln()
    end
end

-- Nach einem Auftritt erst eine Atempause, damit der Held sich ordnen kann
function B:los(pause)
    self.lauf = go(function()
        if pause then self:lauern(pause) end
        self:denken()
    end)
end

function B:taumeln()
    if
        self.zustand == "bruch"
        or self.zustand == "opfer"
        or self.zustand == "wende"
        or self.zustand == "nova"
        or self.dash
        or self.zustand == "szene"
    then
        return
    end
    local ohne = self.ohne
    self:halt()
    self.zustand = "taumelt"
    self:clip_an(if self.stufe >= 3 then "z_taumeln" else "taumeln", { fade = 0.06 })
    if ohne then self:neben(function()
        self:rueckruf()
        self:waffe_da()
    end) end
    self.lauf = go(function()
        self:bis("frei")
        wait(0.35)
        self:denken()
    end)
end

function B:brechen()
    if self.zustand == "bruch" or self.zustand == "opfer" or self.zustand == "nova" or self.f:tot() then return end
    self:halt()
    if self.glefe and self.glefe.alive then
        self.glefe:remove()
        self.glefe = nil
    end
    self:waffe_da()
    self.zustand = "bruch"
    self.f.haltung_fest = true
    self.f.haltung = 0
    self.tempo = 1
    self:clip_an("bruch", { fade = 0.08, hold = true })
    W.klang("orun_schmerz", self.e.pos, { range = 90 })
    W.zeitlupe(0.35, 0.35, 0.4)
    W.ring(boden(self.e.pos), 0.5, 5, 0.5, { 5, 3.6, 1.6, 0.9 }, 0.5)
    emit("orun_bricht", { b = self })
    self.lauf = go(function()
        self:bis("knie")
        self.f.offen = true
        self.e:base("am_boden")
        wait(WERTE.gebrochen)
        self.f.offen = false
        self:clip_an("bruch_auf")
        self:auf()
        self:bis("frei")
        self:denken()
    end)
end

function B:auf()
    self.f.haltung_fest = false
    self.f.max_haltung *= 1 + WERTE.haltung_mehr
    self.f.haltung = self.f.max_haltung
    self:grund()
end

-- Vollstreckung: beide Clips laufen im gleichen Takt
function B:opfern()
    self:halt()
    self.zustand = "opfer"
    self.f.offen = false
    self.f.haltung_fest = true
    self:clip_an("opfer", { fade = 0.12, hold = true })
    self.lauf = go(function()
        self:bis("frei")
        if self.f.leben <= 0 then
            self.f.leben = 0
            self:melden_fall()
        else
            self:auf()
            self.zustand = "frei"
            self:lauern(0.8)
            self:denken()
        end
    end)
end

function B:vollstreckt(was)
    if self.zustand ~= "opfer" then return end
    local s = self.h.WERTE.hiebe.vollstreckung[was]
    local p = self.e:bone("chest")
    local r = dir_of(self.h.e.yaw)
    kern.treffen(self.f, self.h.f, { name = "vollstreckung", schaden = s, haltung = 0, stark = true }, p, r)
    W.funken(p, -r, 70, { 2, 9, 5, 1 })
    W.glut(p, 40, 4)
    W.licht(p - r, { 0.4, 1, 0.7 }, 240, 0.35, 16)
    W.klang("treffer_stein", p)
    W.beben(if was == "schnitt" then 0.9 else 0.5)
    if was == "schnitt" then W.zeitlupe(0.25, 0.28, 0.45) end
end

function B:fallen()
    if self.zustand == "opfer" then return end
    self:melden_fall()
end

function B:melden_fall()
    self:halt()
    self:raeumen()
    self.glefe = nil
    self.zustand = "szene"
    self.f.offen = false
    self.f.haltung_fest = true
    W.zeit_normal()
    emit("orun_faellt", { b = self, stufe = self.stufe })
end

return B
