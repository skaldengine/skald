-- Orun, Glefe werfen und zurückrufen.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local ANG = O.ANG
local BLITZ = O.BLITZ
local boden, tat = O.boden, O.tat
local B = {}

local function legen(e, p, r)
    local h = mag(flat(r))
    e.pos = p
    e:rotate(yaw_to(v3(), r) - 90 + 180, 0, math.deg(math.atan2(-r.y, h)) * -1)
end

function B:werfen()
    local s = self.e:bone("hand_r")
    local a = ANG.z_wurf
    self.ohne = true
    self.waffe.visible = false
    local g = self:merken(world:spawn { name = "wurfglefe", model = "glefe", pos = s, scale = self.e.scale, glow = 1 })
    self.glefe = g
    local ziel = boden(self.h.e.pos + flat(self.h.e.vel) * 0.22) + UP * 0.35
    local r = norm(ziel - s)
    local act = tat("z_wurf")
    local hat = false
    kern.merke("z_wurf", "schlag")
    W.klang("glefe_schwung", s, { pitch = 0.7, range = 90 })
    W.licht(s, { 0.4, 1, 0.8 }, 200, 0.3, 16)
    local p, alt = s, s
    kern.gefahr(1.2, function(x, v)
        local d = flat(x - p)
        return math.abs(vector.dot(d, norm(flat(dir_of(yaw_to(v3(), r) + 90))))) < 0.8
            and vector.dot(d, norm(flat(r))) > -1
            and vector.dot(d, norm(flat(r))) < a.tempo * v + 1
    end)
    while p.y > 0.25 and mag(flat(p)) < 18.6 do
        if not g.alive then return end
        local dt = time.dt
        alt = p
        p += r * (a.tempo * dt)
        legen(g, p, r)
        fx:bolt { from = alt - r * 1.5, to = p + r * 2.6, color = BLITZ, width = 0.05, life = 0.12, jag = 0.35 }
        fx:burst {
            kind = "cinders",
            pos = p,
            count = 5,
            area = v3(0.2, 0.2, 0.2),
            vel = v3(),
            spread = 1,
            size = 0.014,
            life = 0.6,
            color = { 1.4, 7, 4, 1 },
        }
        if not hat then
            local k = self.h.e.pos + UP * 0.95
            local u = clamp(vector.dot(k - alt, r), 0, mag(p - alt) + 2.4)
            local x = alt + r * u
            if mag(flat(k - x)) < 0.55 and math.abs(k.y - x.y) < 1.1 then
                hat = true
                kern.treffen(self.h.f, self.f, act, x, r)
            end
        end
        wait(0)
    end
    if not g.alive then return end
    p = v3(p.x, 0.9, p.z)
    legen(g, p, norm(r * 0.6 - UP))
    self.steckt = p
    W.blitz(boden(p), 1)
    W.warnkreis(boden(p), 2.4, 0.42, { 0.9, 4.2, 2.6, 0.4 })
    -- Der Stab leitet noch einmal nach
    kern.gefahr(0.45, function(x) return dist(x, p) < 2.7 end, function(x) return x - p end)
    wait(0.42)
    kern.flaeche(self.f, {
        ort = boden(p),
        radius = 2.4,
        act = tat("z_wurf", { name = "nachschlag", schaden = 14, art = "leicht" }),
        hoehe = 1.2,
    })
    for _ = 1, 5 do
        local w = dir_of(rand(0, 360)) * rand(1, 2.3)
        W.knistern(p + UP, boden(p + w), 2)
    end
end

function B:rueckruf()
    local g = self.glefe
    if not g or not g.alive then
        self:waffe_da()
        return
    end
    local p, t, d, hat = self.steckt or g.pos, 0, 0.56, false
    local act = tat("z_wurf", { name = "rueckruf", schaden = ANG.z_wurf.rueckweg, art = "schwer" })
    kern.merke("rueckruf", "schlag")
    W.klang("glefe_schwung", p, { pitch = 1.3, range = 90 })
    W.funken(p, UP, 30, BLITZ)
    W.steine(boden(p), 8, 4)
    local a = p
    kern.gefahr(d, function(x, v)
        local q = clamp((t + v) / d, 0, 1) ^ 1.6
        return mag(flat(lerp(a, self.e:bone("hand_r"), q) - x)) < 1.3
    end)
    while t < d and g.alive do
        t += time.dt
        local q = clamp(t / d, 0, 1) ^ 1.6
        local z = self.e:bone("hand_r")
        local x = lerp(a, z, q) + UP * (math.sin(q * math.pi) * 0.35)
        local r = norm(x - p + v3(0, 0, 1e-4))
        legen(g, x, r)
        fx:bolt { from = p, to = x + r * 0.4, color = BLITZ, width = 0.04, life = 0.14, jag = 0.3 }
        local k = self.h.e.pos + UP * 1.0
        local u = clamp(vector.dot(k - p, r), -1, mag(x - p) + 1)
        local c = p + r * u
        if not hat and mag(flat(k - c)) < 0.6 and math.abs(k.y - c.y) < 1.1 then
            hat = true
            kern.treffen(self.h.f, self.f, act, c, r)
        end
        p = x
        wait(0)
    end
    if g.alive then g:remove() end
    self.glefe = nil
end

return B
