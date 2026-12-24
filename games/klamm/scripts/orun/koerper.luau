-- Orun, Körper: Abstand und Blick, laufende Nebensachen, Clips abspielen und auf ihre Zeichen warten.
local W = require("wirkung")
local O = require("orun/basis")
local boden = O.boden
local B = {}

function B:abstand() return dist(self.e.pos, self.h.e.pos) end
function B:winkel() return wrap(yaw_to(self.e.pos, self.h.e.pos) - self.e.yaw) end
function B:vorn(d) return self.e.pos + dir_of(self.e.yaw) * d end

-- Läuft neben der Hauptsache her und endet mit ihr, wenn Orun fällt oder die Gestalt wechselt
function B:neben(f)
    local g
    g = go(function()
        f()
        if g then self.neben_[g] = nil end
    end)
    self.neben_[g] = true
    return g
end

function B:raeumen()
    for g in self.neben_ do
        stop(g)
    end
    self.neben_ = {}
    for _, e in self.sachen do
        if e.alive then e:remove() end
    end
    self.sachen = {}
    self:waffe_da()
    self.weite = 0
end

function B:merken(e)
    table.insert(self.sachen, e)
    return e
end

function B:waffe_da()
    if self.waffe then self.waffe.visible = true end
    self.ohne = false
end

-- Ganze Maske und Robe, oder zerbrochen und offen
function B:gestalt(zorn)
    local m = if zorn then "orun_zorn" else "orun"
    if self.e.model ~= m then self.e.model = m end
    self.e.glow = if zorn then 1.4 else 1
end

function B:halt()
    if self.lauf then
        stop(self.lauf)
        self.lauf = nil
    end
    self.f:stumpf()
    W.spur_aus(self.e)
    self.gang = nil
    self.schneidet = false
    self.krallt = false
    self.e.vel = v3()
    self.flug, self.dash, self.wirbelt = nil, nil, nil
    self.drehrate = 0
    self.e.root_scale = 1
    self.e.visible, self.e.hurtable, self.e.solid, self.e.sinks = true, true, true, false
    if self.waffe and not self.ohne then self.waffe.visible = true end
    if self.hat then
        self.hat = false
        self:loslassen()
    end
end

function B:clip_an(name, o)
    o = o or {}
    self.flag, self.clip, self.verzug_t, self.krallt = {}, name, 0, false
    self.e:play(
        name,
        { fade = o.fade or 0.16, speed = (o.tempo or 1) * self.tempo, hold = o.hold, start = o.start or 0 }
    )
    self.clip_tempo = (o.tempo or 1) * self.tempo
end

-- Wartet auf ein Zeichen des laufenden Clips
function B:bis(n, max)
    wait_for(function() return self.flag[n] or self.flag.ende end, max or 9)
    return self.flag[n] == true
end

function B:grund()
    self.e:base(
        if self.stufe >= 4
            then "z_muede"
            elseif self.stufe == 3 then "z_stand"
            elseif self.stolz then "wacht"
            else "lauern"
    )
end

function B:schritt(ev)
    if self.zustand == "wartet" then return end
    W.klang("orun_schritt", ev.pos, { vol = 0.5 + 0.4 * clamp(ev.force or 1, 0, 1), range = 55 })
    W.staub(ev.pos, 5, 0.2, 1)
    W.beben(0.13, ev.pos)
end

-- Spitze der Klinge am Boden
function B:spitze()
    local _, s = self.e:blade()
    return boden(s)
end

function B:spitze_oben()
    local _, s = self.e:blade()
    return s
end

return B
