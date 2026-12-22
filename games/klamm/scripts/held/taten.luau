-- Held, Taten ohne Klinge: ausweichen, rollen, springen, trinken.
local wirkung = require("wirkung")
local B = require("held/basis")
local A, R = B.WERTE.abwehr, B.WERTE.ausdauer_regeln
local H = {}

function H:ausweichen()
    if not self:kann() then return false end
    self.konter = 0
    local r = self.wohin
    self:merke("ausweichen")
    if self.zustand == "schritt" then
        -- Zweimal gedrückt: Rolle, in Laufrichtung
        local y = if r then yaw_to(v3(), r) elseif self.schritt_yaw then self.schritt_yaw else self.e.yaw
        self:zahle(R.rolle)
        self:setze("rolle", "rolle", { fade = 0.06 })
        self.e.yaw = y
        self.f.unverwundbar = A.rolle_unverwundbar[2]
        self.ist_perfekt = true
        return true
    end
    self:zahle(R.schritt)
    local clip, achse = "schritt_h", 180
    if r then
        local y = yaw_to(v3(), r)
        if self.ziel and not self.rennt then
            local w = wrap(y - self.e.yaw)
            if math.abs(w) < 45 then
                clip, achse = "schritt_v", 0
            elseif math.abs(w) > 135 then
                clip, achse = "schritt_h", 180
            elseif w > 0 then
                clip, achse = "schritt_l", 90
            else
                clip, achse = "schritt_r", -90
            end
        else
            clip, achse = "schritt_v", 0
        end
        self.schritt_yaw = y
        self.zielyaw = y - achse
    else
        self.schritt_yaw = self.e.yaw + 180
        self.zielyaw = self.e.yaw
    end
    self:setze("schritt", clip, { fade = 0.05 })
    self.f.unverwundbar = A.schritt_unverwundbar[2]
    self.ist_perfekt = false
    return true
end

function H:springen()
    if not self:kann() then return false end
    self:zahle(R.sprung)
    local v = self.e.vel
    self:setze("luft", "absprung", { hold = true, fade = 0.08, start = 0.06 })
    self.e.jump = 6.4
    self.e.vel = v
    self.luft_v = v
    self.sprung_schlug, self.schlagt, self.luft_t = false, false, 0
    wirkung.klang("held_laut", self.e.pos, { vol = 0.5 })
    wirkung.staub(self.e.pos, 4, 0.12)
    return true
end

function H:heilen()
    if self.flaschen <= 0 then
        wirkung.klang("ui_zurueck")
        return true
    end
    self:setze("heilen", "heilen", { fade = 0.12 })
    self:merke("heilen")
    return true
end

return H
