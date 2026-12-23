-- Held, ein Schritt: Ausdauer, Eingabe, dann je Zustand laden, fliegen, liegen, blocken, gehen.
local wirkung = require("wirkung")
local B = require("held/basis")
local mag = vector.magnitude
local REGELN = B.REGELN
local A, T, R = B.WERTE.abwehr, B.WERTE.tempo, B.WERTE.ausdauer_regeln
local H = {}

-- ziel: Kämpfer oder nil
function H:lenken(dt, ziel)
    local e = self.e
    self.t += dt
    self.ziel = ziel
    self.merk_t -= dt
    self.konter = math.max(0, self.konter - dt)
    if self.zustand == "frei" or self.frei then
        self.kette_t += dt
    end
    self:erholen(dt)
    if self.zustand == "tot" or self.zustand == "szene" or self.zustand == "gegriffen" then return end
    local l = self:stock()
    self:tasten(dt)
    if self:will_vollstrecken(ziel) then
        self.merk = nil
        self:vollstrecken(ziel)
        return
    end
    if self.merk then self:handeln() end
    local z = self.zustand
    -- Zielen im Ausholen
    if self.drehrate > 0 then
        local y = if ziel then yaw_to(e.pos, ziel.e.pos) elseif self.wohin then yaw_to(v3(), self.wohin) else e.yaw
        turn(e, y, self.drehrate, dt)
    end
    if z == "schritt" and self.zielyaw and self.t < 0.12 then turn(e, self.zielyaw, 1500, dt) end
    if z == "laden" then
        self:laedt()
        return
    end
    self.bereit = false
    if z == "luft" then
        self:fliegen(dt)
    elseif z == "boden" then
        self:liegen()
    else
        self:blocken()
        self:gehen(dt, l)
    end
end

function H:erholen(dt)
    self.warte = math.max(0, self.warte - dt)
    if self.warte <= 0 and not self.rennt and self.zustand ~= "laden" then
        self.ausdauer =
            math.min(self.max_ausdauer, self.ausdauer + (if self.haelt then R.erholung_block else R.erholung) * dt)
    end
end

-- Laden: Loslassen löst den Hieb
function H:laedt()
    if (not input:down("heavy") and self.bereit) or self.t > 2.5 then
        self.bereit = false
        self:entladen()
    end
end

-- In der Luft
function H:fliegen(dt)
    local e = self.e
    self.luft_t += dt
    e.vel = (self.luft_v or v3()) + (if self.wohin then self.wohin * 1.4 else v3())
    if e.grounded and self.luft_t > 0.12 then
        wirkung.staub(e.pos, 8, 0.16)
        wirkung.klang("schritt_stein", e.pos)
        if self.schlagt then
            self.zustand = "hieb"
            self.kette = 0
            e.vel = v3()
        else
            self:setze("landen", "landen", { fade = 0.05, weite = 0 })
        end
    end
end

-- Am Boden liegen, geschleudert werden
function H:liegen()
    local e = self.e
    if self.fliegt then
        e.vel = self.flug * math.max(0, 1 - self.t * 0.55)
        if e.grounded and self.t > 0.2 then
            self.fliegt = false
            e.vel = v3()
            wirkung.staub(e.pos, 18, 0.26, 2.4)
            wirkung.beben(0.5)
            wirkung.klang("ruestung", e.pos)
            wirkung.klang("treffer_stein", e.pos)
            self.clip = "umgeworfen"
            e:play("umgeworfen", { start = 0.42, fade = 0.08, hold = true })
            self.t = 0.42
            self.e.root_scale = 0.8
        end
        return
    end
    local rolle = self.merk == "dodge" and self.t > 0.62
    if rolle then
        self.merk = nil
        self.zustand = "schritt"
        self:ausweichen()
        return
    end
    if self.t > 1.05 then
        self:setze("aufstehen", "aufstehen", { fade = 0.12 })
        self.f.unverwundbar = 0.95 + A.nach_aufstehen
    end
end

-- Block halten
function H:blocken()
    local z = self.zustand
    if
        z == "frei"
        or z == "block"
        or ((z == "parade" or z == "blocktreffer") and self.frei)
        or (self.weg and REGELN[z] and REGELN[z].block and self.haelt_wunsch and self.haelt_frisch)
    then
        if self.haelt_wunsch and self.ausdauer > 0 then
            if z ~= "block" then
                if z ~= "frei" then self:loese(0.10) end
                self.zustand = "block"
                self.weg, self.frei = true, true
            end
            self.haelt = true
        elseif z == "block" then
            self.zustand = "frei"
            self.haelt = false
        else
            self.haelt = false
        end
    end
end

function H:gehen(dt, l)
    local e, ziel, z = self.e, self.ziel, self.zustand
    e:base(if z == "block" then "block" elseif self.im_kampf or ziel then "kampf" else "stand")
    -- Laufen bricht den Ausklang eines Hiebs ab
    if z ~= "frei" and z ~= "block" and self.frei and self.wohin and z ~= "vollstrecken" then
        self:loese(0.22)
        z = "frei"
    end
    local geht = z == "frei" or z == "block" or z == "heilen"
    if not geht then
        self.rennt = false
        self.tempo_jetzt = 0
        return
    end
    local v = 0
    self.rennt = false
    if self.wohin then
        if z == "heilen" then
            v = T.heilen
        elseif z == "block" then
            v = T.block
        elseif input:down("walk") then
            v = T.gehen
        elseif input:down("sprint") and self.ausdauer > 0 and not self.atemlos then
            v = T.rennen
            self.rennt = true
        else
            v = T.laufen * (if l < 0.6 then 0.45 else 1)
        end
    end
    if self.rennt then
        self.ausdauer -= R.rennen * dt
        self.warte = 0.25
        if self.ausdauer <= 0 then self.atemlos = true end
    end
    if self.atemlos and not input:down("sprint") or self.ausdauer > 30 then self.atemlos = false end
    e.vel = if self.wohin then self.wohin * v else v3()
    self.tempo_jetzt = mag(flat(e.vel))
    -- Rückwärts rennt niemand: Wer im Laufen vom Gegner weg will, dreht ihm den Rücken zu
    local weg = 0
    if ziel and v > T.gehen * 1.3 and z == "frei" then
        weg = -vector.dot(self.wohin, vector.normalize(flat(ziel.e.pos - e.pos) + v3(0, 0, 1e-4)))
    end
    self.flieht = weg > (if self.flieht then 0.25 else 0.5)
    if ziel and not self.rennt and not self.flieht then
        turn(e, yaw_to(e.pos, ziel.e.pos), T.wenden, dt)
    elseif self.wohin then
        turn(e, yaw_to(v3(), self.wohin), T.wenden, dt)
    end
end

return H
