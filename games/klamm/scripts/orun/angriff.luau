-- Orun, Angreifen: ein Schlag, seine Folgen, ganze Ketten und die Angriffe mit eigenem Ablauf.
local W = require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local ANG, RHY = O.ANG, O.RHY
local JADE = O.JADE
local boden, tat = O.boden, O.tat
local B = {}

-- Ein Schlag. Gibt den Namen des nächsten Glieds zurück, wenn die Kette weitergeht
function B:schlag(name)
    local a, r, h = ANG[name], RHY[self.stufe], self.h
    self.zustand, self.gang, self.e.vel = "angriff", nil, v3()
    self.zuletzt[name] = self.uhr
    self.letzter = name
    self.act = {
        name = name,
        schaden = a.schaden * r.schaden,
        haltung = a.haltung,
        art = a.art,
        radius = a.radius,
        knochen = a.knochen,
        unblockbar = a.art == "griff",
        einmal = true,
    }
    -- Wer nur rollt, bekommt mehr verzögerte Schläge
    local pv = (a.verzug or r.verzug) + 0.12 * math.min(h:oft("ausweichen", 4), 3)
    self.verzug = rand() < pv
    self.drehrate, self.zielt = (a.drehen or 120), true
    self.weg, self.zielab = a.weg, a.ziel
    self:clip_an(name)
    if name == "wirbel" then return self:wirbeln() end
    if name == "z_dash" then return self:rauchschritt() end
    self:bis("kette")
    if name == "z_griff" and self.hat then
        self:halten_griff()
        return nil
    end
    if self.flag.ende then return nil end
    return self:folge(a)
end

function B:folge(a)
    if not a.folgt then return nil end
    local d, w, q = self:abstand(), math.abs(self:winkel()), rand()
    if self.h.f:tot() then return nil end
    for n, p in a.folgt do
        local z = ANG[n]
        if n == "kehre" and w < 100 then continue end
        if n ~= "kehre" and n ~= "z_dash" and (w > 100 or d > (z.fern or 7.5)) then continue end
        if q < p then return n end
        q -= p
    end
    -- Steht der Held nach der Kette im Rücken, kehrt er sich um
    if self.stufe <= 2 and w > 120 and d < 4.2 and rand() < 0.35 then return "kehre" end
    return nil
end

function B:kette(name)
    local n, k = name, 0
    while n and k < 6 do
        n = self:schlag(n)
        k += 1
    end
    self:bis("frei")
    self.zustand = "frei"
    self.act = nil
end

function B:wirbeln()
    self:clip_an("wirbel_an")
    self:bis("los")
    self.runde = 0
    local n = math.floor(rand(ANG.wirbel.runden[1], ANG.wirbel.runden[2] + 0.99))
    self:clip_an("wirbel", { fade = 0.05 })
    self.wirbelt = true
    W.spur(self.e, JADE, 0.4, 0.5)
    wait_for(function() return self.runde >= n end, 6)
    self.wirbelt = false
    self.f:stumpf()
    self:clip_an("wirbel_aus", { fade = 0.06 })
    self.drehrate = 60
    self:bis("aus")
    self.drehrate = 0
    self:bis("frei")
    return nil
end

function B:rauchschritt()
    self:bis("weg_rauch")
    wait(0)
    local d = self.dash
    local h, e = self.h.e, self.e
    if d then
        -- Er taucht neben dem Helden wieder auf. Rauch am Boden zeigt die Stelle vorher
        wait(d.d * 0.4)
        -- Seitlich oder vorn im Bild, nie dort, wo die Kamera steht: sonst sieht man ihn nicht kommen
        local blick = yaw_to(cam.pos, h.pos)
        local y = blick + (if rand() < 0.5 then 1 else -1) * (if rand() < 0.65 then rand(65, 110) else rand(10, 50))
        local p = h.pos + flat(h.vel) * 0.25 + dir_of(y) * 3.4
        if mag(flat(p)) > 15.5 then p = norm(flat(p)) * 15.5 end
        p = boden(p)
        W.warnkreis(p, 1.5, d.d * 0.6)
        W.rauch(p + UP * 0.6, 18)
        wait(d.d * 0.6)
        e:teleport(p, yaw_to(p, h.pos))
        e.visible, e.hurtable, e.solid = true, true, true
        if self.waffe then self.waffe.visible = true end
        W.rauch(p + UP * 2.2, 40)
        W.klang("jadefeuer_stoss", p, { pitch = 0.9, range = 80 })
        self.dash = nil
        self.drehrate = 400
        self:clip_an("z_dash", { start = 0.62, tempo = 0.72, fade = 0 })
    end
    self:bis("kette")
    if self.flag.ende then return nil end
    return self:folge(ANG.z_dash)
end

function B:wurf()
    self:schlag("z_wurf")
    self:bis("frei")
    self.zustand = "frei"
    -- Ohne Glefe: ein Krallenhieb, wenn der Held kommt, dann ruft er sie zurück
    self.gang = { art = "steht" }
    wait(0.35)
    self.gang = nil
    if self:abstand() < 4 and rand() < 0.6 then
        self:schlag("z_kralle")
        self:bis("frei")
    end
    self.zustand = "angriff"
    self:clip_an("z_rueckruf")
    self.act = nil
    self:bis("frei")
    self:waffe_da()
    self.zustand = "frei"
end

function B:mit_drache(n)
    self.zustand, self.zuletzt[n], self.drache_t = "angriff", self.uhr, self.uhr
    self.act = nil
    self:clip_an("z_schrei")
    self:bis("schrei")
    self.weite = 5
    local a = tat(n)
    local dauer = if n == "schweif" then self.drache:schweif(self, a) else self.drache:atem(self, a)
    self:bis("frei")
    self.zustand = "frei"
    -- Er hält Abstand, solange der Drache arbeitet
    local t = 0
    while t < dauer - 1.6 do
        t += time.dt
        self.gang = { art = if self:abstand() < 6 then "weg" else "kreist", seite = 1 }
        wait(0)
    end
    self.gang = nil
    self.weite = 0
end

return B
