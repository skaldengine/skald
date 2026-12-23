-- Ein Wolf der Klamm: Kämpfer aus kern.luau, so verkleidet, wie skald/pack seine Tiere haben will.
--   local w = wolf.neu(e, { leben, haltung })     w.k = der Kämpfer
local kern, W = require("kern"), require("wirkung")
local T = {}
local mag, norm = vector.magnitude, vector.normalize

local function feld(t, n)
    if n == "hp" then return t.k.leben end
    if n == "max_hp" then return t.k.max end
    return T[n]
end

function T:dead() return self.k:tot() end
function T:ready() return self.kann and not self.k:tot() end

function T:frei()
    self.kann, self.act, self.dreht = true, nil, 0
    self.k:stumpf()
end

function T:attack(a)
    self.kann, self.dreht = false, a.turn or 0
    self.act = {
        name = a.clip,
        schaden = a.damage,
        haltung = a.poise,
        radius = a.radius,
        knochen = a.bone,
        art = a.art,
        einmal = true,
    }
    self.e.vel = v3()
    self.e:play(a.clip, { fade = 0.12 })
end

function T:action(_, clip, o)
    self:frei()
    self.kann = false
    self.e.vel = v3()
    self.e:play(clip, o)
end

function T:update(dt, ziel)
    if self.dreht > 0 and ziel then turn(self.e, yaw_to(self.e.pos, ziel.pos), self.dreht, dt) end
end

local M = {}

function M.neu(e, o)
    local k = kern.neu(e, { leben = o.leben, haltung = o.haltung, team = "rudel" })
    local w = setmetatable({ e = e, k = k, kann = true, dreht = 0 }, { __index = feld })
    k.wolf = w
    k.zeichen = function(_, n)
        if n == "an" and w.act then
            k:scharf(w.act)
            W.klang("vierbeiner_biss", e:bone("head"), { vol = 0.8 })
        elseif n == "frei" then
            w.kann = true
        elseif n == "drehen_aus" then
            w.dreht = 0
        end
    end
    k.fertig = function()
        if not k:tot() then w:frei() end
    end
    return w
end

on("treffer", function(ev)
    local w = ev.f.wolf
    if not w then return end
    local r = flat(ev.richtung)
    -- Der rote Bildrand gehört dem Helden
    local rot = W.rot
    W.verletzt(ev.ort, if mag(r) > 0.1 then norm(r) else UP, ev.act.stark == true)
    W.rot = rot
    W.klang("treffer_fleisch", ev.ort)
    W.halt(if ev.act.stark then 0.09 else 0.05)
    W.beben(if ev.act.stark then 0.45 else 0.22)
    w.e:flinch(r * 3)
end)
-- skald/pack hört auf stagger und death
on("haltung_bricht", function(ev)
    local k = ev.f
    if not k.wolf then return end
    k.haltung = k.max_haltung
    emit("stagger", { f = k.wolf })
end)
on("parade", function(ev)
    if ev.von and ev.von.wolf then emit("stagger", { f = ev.von.wolf }) end
end)
on("gefallen", function(ev)
    if ev.f.wolf then emit("death", { f = ev.f.wolf }) end
end)

return M
