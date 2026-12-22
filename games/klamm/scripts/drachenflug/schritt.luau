-- Drachenflug, ein Schritt: Tempo aus Kraft, Gefälle und Luft, dann die Schubwelle, die der Hals nach hinten gibt.
local linien = require("drachenflug/linien")
local sin = math.sin
local wert, wunsch = linien.wert, linien.wunsch
local D = {}

function D:schritt(dt)
    local A = self.art
    self.t += dt
    self.uhr += dt
    local b = self:antrieb(dt)
    if A.vor then A.vor(self, dt) end
    self:schubwelle(dt)
    local pts, ups = self:biege(dt, b)
    self:schaue(dt, b, pts, ups)
    self:lege(dt, pts, ups)
    self:maulen(dt)
    A.glieder(self, dt)
end

-- Tempo aus Kraft, Gefälle und Luft. Gibt die Bahn dieses Schritts zurück
function D:antrieb(dt)
    local A, b = self.art, self.bahn
    local kraft = 0
    if self.modus == "bahn" then
        local s = self.s
        local t = wert(b, "T", math.min(s, #b.P))
        local vw = wunsch(self, s + self.v * 0.7) * self.eile
        local luft, hang = 4.5 * (self.v / 60) ^ 2, 9.81 * 0.72 * t.y
        local will = (vw - self.v) * 1.1 + luft + hang
        local schub = clamp(will, 0, A.schub)
        kraft = schub / A.schub
        local bremse = clamp(will, -9, 0)
        -- Schub kommt in Stößen: der Drache schiebt sich voran und gleitet dazwischen
        self.v = math.max(self.v + (schub * (1 + 0.55 * sin(self.phase + 0.9)) + bremse - luft - hang) * dt, 4)
        self.bremst = -bremse / 9
        self.s += self.v * dt
        for i = #b.rufe, 1, -1 do
            if self.s >= b.rufe[i][1] then
                local f = b.rufe[i][2]
                table.remove(b.rufe, i)
                f(self)
            end
        end
        if self.nachschub and not self.gemeldet and self:rest() < math.max(self.v * 1.6, 30) then
            self.gemeldet = true
            self.nachschub(self)
            b = self.bahn
        end
    else
        self.v = damp(self.v, 0, 1.5, dt)
        kraft = self.schwebe
        self.bremst = 0
    end
    self.kraft = damp(self.kraft, kraft, if kraft > self.kraft then 3.2 else 1.1, dt)
    return b
end

-- Schubwelle: der Hals gibt sie vor, der Leib macht sie später nach
function D:schubwelle(dt)
    local A, K = self.art, self.kraft
    -- Bei wenig Bedarf zwei Stöße, dann gleiten
    if K < 0.42 then
        self.stoss += dt * A.takt[1]
        if self.stoss % 2.6 > 1.35 then
            K *= 0.25
        end
    end
    self.schlag = damp(self.schlag, 0.50 + 0.75 * K, 1.8, dt)
    self.phase += 2 * math.pi * lerp(A.takt[1], A.takt[2], K) * dt
    local ph = self.phase
    self.puffer += dt
    while self.puffer >= 1 / 60 do
        self.puffer -= 1 / 60
        self.kopfnr = self.kopfnr % 360 + 1
        self.hoch[self.kopfnr] = sin(ph + 0.45 * sin(ph)) * self.schlag
        self.quer[self.kopfnr] = sin(ph * 0.5 + 0.8) * (0.35 + 0.65 * self.schlag)
    end
end

-- Den Leib auf seine Punkte legen, Geschwindigkeiten merken: für Treffer und für den nächsten Wechsel
function D:lege(dt, pts, ups)
    local p = self.p
    if p then
        for j = 1, self.art.punkte do
            self.pv[j] = (pts[j] - p[j]) / math.max(dt, 1e-3)
        end
    end
    self.p, self.hoehen = pts, ups
    self.e:body(pts, ups)
end

return D
