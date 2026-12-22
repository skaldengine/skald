-- Orun, Denken: wählt nach Abstand, Winkel und Gewohnheiten des Spielers, wechselt zwischen Druck, Lauern und Ködern.
local O = require("orun/basis")
local WERTE, ANG, RHY = O.WERTE, O.ANG, O.RHY
local von = O.von
local B = {}

function B:waehle()
    local d, w, h, best, summe = self:abstand(), math.abs(self:winkel()), self.h, {}, 0
    local rollt, heilt = h:oft("ausweichen", 3.5) >= 4, self.heil_t < 0.9
    for n, a in ANG do
        if not a.stufen or not table.find(a.stufen, self.stufe) then continue end
        if d < a.nah or d > a.fern or w > a.winkel or (a.winkel_ab and w < a.winkel_ab) then continue end
        if self.uhr - (self.zuletzt[n] or -99) < a.abkling then continue end
        if
            (n == "schweif" or n == "atem")
            and (not self.drache or self.uhr - (self.drache_t or -99) < 16 or self.uhr < 8)
        then
            continue
        end
        local g = a.gewicht
        if n == self.letzter then
            g *= 0.3
        end
        if self.nah_t > 3 and (n == "stiel" or n == "kehre" or n == "z_kralle" or n == "z_dash") then
            g *= 2
        end
        if rollt and (n == "spalter" or n == "blitzruf" or n == "pflanzen" or n == "z_griff" or n == "sense1") then
            g *= 1.8
        end
        if
            heilt
            and (n == "stoss" or n == "ansturm" or n == "z_dash" or n == "z_wurf" or n == "z_hieb1" or n == "sprung")
        then
            g *= 3.5
        end
        -- Was er noch nie gezeigt hat, kommt früher
        if not self.zuletzt[n] then
            g *= 1.7
        end
        summe += g
        table.insert(best, { n, g })
    end
    local q = rand() * summe
    for _, x in best do
        q -= x[2]
        if q <= 0 then return x[1] end
    end
    return nil
end

-- Umkreisen, herankommen oder offen stehen, bis die Pause vorbei ist oder der Held einen Anlass gibt
function B:lauern(s)
    local t, r, h = 0, RHY[self.stufe], self.h
    local koeder = rand() < r.koeder and self:abstand() < 9
    self.stolz = koeder and self.stufe <= 2
    self:grund()
    local seite = if rand() < 0.5 then 1 else -1
    local art = if koeder then "steht" else "kreist"
    local gesehen = nil
    self.zustand = "frei"
    while t < s do
        t += time.dt
        local d = self:abstand()
        self.gang = {
            art = if d > 7.5 and art ~= "steht"
                then "heran"
                elseif d < 2.6 and self.stufe <= 2 and art ~= "steht" then "weg"
                else art,
            seite = seite,
        }
        -- Heilen bestraft er nach einer menschlichen Schrecksekunde
        if self.heil_t < 0.8 and self.heil_t > 0.25 and d < 12 and rand() < 0.10 then break end
        -- Wer in die Pause hinein schlägt, reizt ihn
        if h:oft("hieb", 0.4) > 0 and d < 3.8 then
            gesehen = (gesehen or 0) + time.dt
            if gesehen > (if koeder then 0.35 else 0.95) then break end
        end
        if koeder and d < 3.4 and t > 0.4 then
            if rand() < time.dt * 1.6 then break end
        end
        wait(0)
    end
    self.gang = nil
    self.stolz = false
    self:grund()
end

function B:heran(max)
    local t = 0
    self:grund()
    while t < max and self:abstand() > 4.6 do
        t += time.dt
        self.gang = { art = "eilt" }
        wait(0)
    end
    self.gang = nil
end

function B:denken()
    self.zustand = "frei"
    while true do
        if self.h.f:tot() then
            self.gang = { art = "ruht" }
            self:grund()
            wait(0.3)
            continue
        end
        if self.stufe == 1 and self.f.leben < self.f.max * WERTE.wende then
            self:wende()
        elseif self.stufe == 3 and self.f.leben < self.f.max * WERTE.nova then
            self:aufbaeumen()
        end
        local r = RHY[self.stufe]
        self.tempo = r.tempo
        self.f.verwundbar = r.verwundbar or 1
        local n = math.floor(rand(r.druck[1], r.druck[2] + 0.99))
        for _ = 1, n do
            if self.h.f:tot() then break end
            -- Nicht auf einen Liegenden einschlagen: er tritt zurück und lässt ihn aufstehen
            if self.h.zustand == "boden" or self.h.zustand == "aufstehen" then self:lauern(0.9) end
            local a = self:waehle()
            if not a then
                if math.abs(self:winkel()) > 70 then
                    self.gang = { art = "wendet" }
                    wait(0.25)
                    self.gang = nil
                elseif self:abstand() > 5 then
                    self:heran(rand(0.5, 1.1))
                else
                    self:lauern(0.35)
                end
                a = self:waehle()
            end
            if a == "schweif" or a == "atem" then
                self:mit_drache(a)
            elseif a == "z_wurf" then
                self:wurf()
            elseif a then
                self:kette(a)
            end
            if
                (self.stufe == 1 and self.f.leben < self.f.max * WERTE.wende)
                or (self.stufe == 3 and self.f.leben < self.f.max * WERTE.nova)
            then
                break
            end
            wait(rand(0.05, 0.25))
        end
        if
            not (
                (self.stufe == 1 and self.f.leben < self.f.max * WERTE.wende)
                or (self.stufe == 3 and self.f.leben < self.f.max * WERTE.nova)
            )
        then
            self:lauern(von(r.pause))
        end
    end
end

return B
