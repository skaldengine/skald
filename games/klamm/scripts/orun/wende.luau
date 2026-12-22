-- Orun, Wendepunkte: die Glefe entflammt, und das Aufbäumen kurz vor dem Ende.
local W = require("wirkung")
local O = require("orun/basis")
local mag = vector.magnitude
local RHY = O.RHY
local B = {}

function B:wende()
    self.zustand, self.act = "wende", nil
    self.f.verwundbar = 0.35
    self.f.haltung_fest = true
    self.tempo = 1
    emit("orun_wende", { b = self })
    self:clip_an("entflammen", { fade = 0.25 })
    self:bis("frei")
    self.stufe = 2
    self.f.haltung_fest = false
    self.f.haltung = self.f.max_haltung
    self.f.verwundbar = 1
    self.zustand = "frei"
    self.zuletzt.wirbel = nil
    if self:abstand() > 9 then self:heran(1) end
    self:kette("wirbel")
end

function B:aufbaeumen()
    self.zustand, self.act = "nova", nil
    self.f.unverwundbar = 9
    self.f.haltung_fest = true
    self.tempo = 1
    -- In die Mitte, damit alle drei Kreise gleich weit weg sind
    if mag(flat(self.e.pos)) > 3 then
        W.rauch(self.e.pos + UP * 2.2, 40)
        self.e.visible = false
        if self.waffe then self.waffe.visible = false end
        wait(0.4)
        self.e:teleport(v3(0, 0, 0), yaw_to(v3(), self.h.e.pos))
        self.e.visible = true
        if self.waffe then self.waffe.visible = true end
        W.rauch(UP * 2.2, 40)
    end
    self:clip_an("z_nova", { fade = 0.2 })
    self:bis("aufschlag")
    self.f.unverwundbar = 0
    self.f.haltung_fest = false
    self.stufe = 4
    self.f.verwundbar = RHY[4].verwundbar
    self:grund()
    self:bis("frei")
    self.zustand = "frei"
end

return B
