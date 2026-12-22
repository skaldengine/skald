-- Held, Einstecken: ausweichen im letzten Moment, Parade, Block, Treffer und Tod.
local wirkung = require("wirkung")
local B = require("held/basis")
local mag, norm = vector.magnitude, vector.normalize
local WERTE = B.WERTE
local A, R = B.WERTE.abwehr, B.WERTE.ausdauer_regeln
local H = {}

function H:abwehren(act, von, ort, r)
    if self.zustand == "tot" or self.zustand == "szene" or self.zustand == "vollstrecken" then return "daneben" end
    if self.f.unverwundbar > 0 then
        local aus = self.zustand == "schritt" or self.zustand == "rolle"
        if aus and self.t < A.perfekt and not self.ist_perfekt then
            self.ist_perfekt = true
            self.konter = A.konter_zeit
            self.ausdauer = math.min(self.max_ausdauer, self.ausdauer + 26)
            self:fokus_plus(WERTE.fokus_regeln.perfekt)
            self.f.unverwundbar = math.max(self.f.unverwundbar, 0.5)
            wirkung.zeitlupe(A.zeitlupe, A.zeitlupe_dauer, 0.3)
            wirkung.klang("perfekt", nil, { vol = 0.8 })
            wirkung.kante = 0.5
            emit("perfekt", { h = self, von = von, act = act })
        end
        return "daneben"
    end
    local vorn = von == nil or math.abs(wrap(yaw_to(self.e.pos, von.e.pos) - self.e.yaw)) < 80
    if
        self.haelt
        and vorn
        and act.art ~= "griff"
        and not act.unblockbar
        and (self.zustand == "block" or self.zustand == "blocktreffer" or self.zustand == "parade")
    then
        if self.blockt <= A.parade and not act.unparierbar then
            self:setze("parade", "parade", { fade = 0.03 })
            self.f.unverwundbar = 0.35
            self.blockt = 9
            self.ausdauer = math.min(self.max_ausdauer, self.ausdauer + 18)
            self:fokus_plus(WERTE.fokus_regeln.parade)
            self:merke("parade")
            self.konter = 1.2
            wirkung.klang("parade", ort, { vol = 1 })
            wirkung.abgewehrt(ort, -r, true)
            wirkung.halt(0.13)
            wirkung.beben(0.5)
            return "parade"
        end
        self:merke("block")
        self.f.leben = math.max(1, self.f.leben - act.schaden * A.block_schaden)
        self.ausdauer -= (act.haltung or 20) * A.block_ausdauer
        self.warte = R.pause + 0.25
        wirkung.klang("block", ort)
        wirkung.abgewehrt(ort, -r, false)
        wirkung.halt(0.05)
        wirkung.beben(0.35)
        if self.ausdauer <= 0 then
            self.ausdauer = 0
            self:setze("bruch", "block_bruch", { fade = 0.05 })
            self.haelt = false
            wirkung.klang("held_schmerz", self.e.pos)
        else
            self:setze(
                "blocktreffer",
                "block_treffer",
                { fade = 0.03, weite = clamp((act.haltung or 20) / 26, 0.6, 2.2) }
            )
        end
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
    self.merk = nil
    self.kette = 0
    self:merke("treffer")
    wirkung.verletzt(ev.ort, if mag(r) > 0.1 then norm(r) else UP, art ~= "leicht")
    wirkung.klang("treffer_fleisch", ev.ort)
    wirkung.klang("held_schmerz", self.e.pos, { vol = 0.9 })
    wirkung.halt(if art == "leicht" then 0.05 else 0.10)
    wirkung.beben(if art == "leicht" then 0.35 else 0.8)
    if self.f:tot() then return end
    if self.zustand == "gegriffen" then return end
    self.e.yaw = yaw_to(self.e.pos, von)
    self.haelt = false
    if not self.e.grounded and art ~= "schleudern" then art = "umwerfen" end
    if art == "leicht" then
        self:setze("treffer", "treffer_leicht", { fade = 0.04 })
        self.f.unverwundbar = A.nach_treffer * 0.8
    elseif art == "schwer" then
        self:setze("treffer", "treffer_schwer", { fade = 0.04 })
        self.f.unverwundbar = A.nach_treffer + 0.25
    elseif art == "umwerfen" then
        self:setze("boden", "umgeworfen", { fade = 0.05, hold = true })
        self.f.unverwundbar = 3
    else
        self:setze("boden", "geschleudert", { fade = 0.05, hold = true })
        self.f.unverwundbar = 4
        self.fliegt = true
        self.e.jump = 7.2
        self.flug = dir_of(self.e.yaw) * -(act.wurf or 7.5)
    end
end

function H:sterben()
    self:setze(
        "tot",
        if self.zustand == "boden" or not self.e.grounded then "umgeworfen" else "tod",
        { fade = 0.08, hold = true }
    )
    self.e.hurtable = false
    wirkung.zeit_normal()
    wirkung.klang("tod_held", self.e.pos)
end

return H
