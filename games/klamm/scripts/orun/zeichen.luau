-- Orun, Zeichen aus den Clips: was bei jedem Schlag gleich ist, dazu das Eigene des laufenden Angriffs.
local W = require("wirkung")
local O = require("orun/basis")
local RHY = O.RHY
local JADE = O.JADE
local von = O.von
local ERSTE, ZWEITE = require("orun/schlaege_erste"), require("orun/schlaege_zweite")
local B = {}

function B:zeichen(n, wert)
    self.flag[n] = true
    local e, a = self.e, self.act
    if n == "drehen_aus" then
        self.drehrate = 0
        self.zielt = false
    elseif n == "zoegern" and a and self.verzug then
        self.verzug = false
        self.verzug_t = von(RHY[self.stufe].verzug_dauer)
        e.clip_speed = 0.16
    elseif n == "an" and a then
        self.f:scharf(a)
        self.schneidet, self.f.schaft_w = not a.knochen, nil
        W.spur(e, if self.brennt then JADE else { 1.0, 1.15, 1.2, 0.42 }, if self.brennt then 0.34 else 0.22, 0.52)
        W.klang("glefe_schwung", e.pos, { pitch = if a.art == "schwer" then 1 else 0.86, range = 60 })
        if rand() < 0.55 then W.klang("orun_laut", e.pos, { range = 60 }) end
    elseif n == "aus" then
        W.spur_aus(e)
        self.schneidet = false
    elseif n == "knie" then
        W.klang("orun_schritt", e.pos, { pitch = 0.8 })
        W.staub(self:vorn(0.8), 16, 0.34, 2.4)
        W.beben(0.6, e.pos)
    end
    local t = self.clip and (ERSTE[self.clip] or ZWEITE[self.clip])
    if t and t[n] then t[n](self, a, wert) end
end

return B
