-- Orun, Jadefeuer: Kraft in der Klinge, fliegender Bogen, Riss, Druckring und die Welle vom Rand zur Mitte.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local ANG = O.ANG
local JADEHELL = O.JADEHELL
local tat = O.tat
local B = {}

-- Kraft sammelt sich in der Klinge
function B:laden(d)
    W.klang("blitz_ladung", self.e.pos, { range = 70 })
    self:neben(function()
        local t = 0
        while t < d do
            t += wait(0.06)
            local a, s = self.e:blade()
            W.knistern(lerp(a, s, rand()), s + v3(rand(-1.4, 1.4), rand(-1, 1.4), rand(-1.4, 1.4)), 1.2)
            fx:burst {
                kind = "cinders",
                pos = s,
                count = 4,
                area = v3(1.2, 1.2, 1.2),
                vel = v3(),
                spread = 0.4,
                size = 0.013,
                life = 0.5,
                color = { 1.4, 7, 4, 1 },
            }
            W.licht(s, { 0.35, 1, 0.7 }, 60, 0.12, 12)
        end
    end)
end

-- Fliegender Feuerbogen: quer zur Flugrichtung 3,4 m breit, hüfthoch. Durchrollen oder zur Seite
function B:bogen()
    local a = ANG.bogen
    local p = self:vorn(1.6) + UP * 0.95
    local y = yaw_to(p, self.h.e.pos + flat(self.h.e.vel) * 0.18)
    local r, q = dir_of(y), dir_of(y + 90)
    local act, s, hat = tat("bogen"), 0, false
    kern.gefahr(a.weite / a.tempo, function(x, v)
        local d = flat(x - p)
        return math.abs(vector.dot(d, q)) < 1.8 and math.abs(vector.dot(d, r) - s - a.tempo * v) < 0.7
    end)
    kern.merke("bogen", "schlag")
    W.klang("jadefeuer_stoss", p, { vol = 0.8, range = 60 })
    local bild = self:merken(world:spawn {
        name = "feuerbogen",
        model = "feuerbogen",
        pos = p,
        rot = { y, 0, 0 },
        scale = 0.4,
        glow = 1,
        rt = false,
        snow = 0,
    })
    while s < a.weite and bild.alive do
        local dt = time.dt
        s += a.tempo * dt
        local m = p + r * s
        if mag(flat(m)) > 20 then break end
        local k = 1 - 0.5 * smooth(s / a.weite)
        bild.pos = m
        bild.scale = clamp(0.4 + s * 0.4, 0, 1)
        bild:rotate(y, 0, 5 * math.sin(s * 1.7))
        bild.glow = k * rand(0.22, 0.36)
        bild.dissolve = clamp((s / a.weite - 0.8) / 0.2, 0, 1)
        for i = -4, 4 do
            local u = i / 4
            local x = m + q * (u * 1.75) - r * (u * u * 0.75) + UP * (u * 0.22)
            if rand() < 0.8 then
                fx:burst {
                    kind = "flames",
                    pos = x,
                    count = 1,
                    area = v3(0.1, 0.1, 0.1),
                    vel = r * 5 + UP * 0.6,
                    spread = 0.5,
                    size = 0.34,
                    grow = 0.5,
                    life = 0.34,
                    color = W.jade,
                }
            end
        end
        if math.floor(s / 2.4) ~= math.floor((s - a.tempo * dt) / 2.4) then
            W.licht(m, { 0.3, 1, 0.65 }, 46, 0.3, 10)
        end
        if not hat then
            local d = flat(self.h.e.pos - m)
            if
                math.abs(vector.dot(d, q)) < 1.75
                and math.abs(vector.dot(d, r) + 0.2) < 0.55
                and self.h.f:hoehe() < 1.15
            then
                hat = true
                kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP, r)
            end
        end
        wait(0)
    end
    if bild.alive then bild:remove() end
end

-- Der Boden reißt auf, Feuer schießt heraus
function B:riss(p, yaw)
    local a = ANG.riss
    local r, q = dir_of(yaw), dir_of(yaw + 90)
    local act, s, n, hat = tat("riss"), 0.4, 0, false
    kern.gefahr(a.weite / a.tempo, function(x, v)
        local d = flat(x - p)
        local l = vector.dot(d, r)
        return math.abs(vector.dot(d, q)) < 0.8 and l > s - 1 and l < s + a.tempo * v + 0.5
    end)
    kern.merke("riss", "schlag")
    W.klang("jadefeuer_stoss", p, { range = 60 })
    while s < a.weite do
        local dt = time.dt
        s += a.tempo * dt
        while n * 0.95 < s do
            local x = p + r * (n * 0.95)
            if mag(flat(x)) > 18.5 then
                s = 99
                break
            end
            W.zeichen("spalt", x, yaw, 1.05, 3.4, { glut = 6, wachs = 0.05 })
            W.flamme(x + r * 0.5, 9, 0.62, v3(0.18, 0.05, 0.3), 3.6)
            W.steine(x, 3, 4)
            if n % 3 == 0 then
                W.licht(x + UP * 0.7, { 0.3, 1, 0.65 }, 70, 0.7, 11)
                W.beben(0.16, x)
            end
            n += 1
        end
        if not hat then
            local d = flat(self.h.e.pos - p)
            local l = vector.dot(d, r)
            if
                l > s - 2.2
                and l < s + 0.5
                and l > 0.2
                and math.abs(vector.dot(d, q)) < 0.75
                and self.h.f:hoehe() < 0.7
            then
                hat = true
                kern.treffen(
                    self.h.f,
                    self.f,
                    act,
                    self.h.e.pos + UP * 0.8,
                    norm(q * vector.dot(d, q) + r * 0.6 + v3(0, 0, 0.001))
                )
            end
        end
        wait(0)
    end
end

-- Welle am Boden: springen oder durchrollen
function B:druckring(p, a, z, dauer, act)
    local t, hat = 0, false
    kern.merke(act.name, "schlag")
    kern.gefahr(dauer, function(x, v) return math.abs(dist(x, p) - W.ring_radius(a, z, (t + v) / dauer)) < 0.8 end)
    while t < dauer do
        t += wait(0)
        local r = W.ring_radius(a, z, t / dauer)
        local d = flat(self.h.e.pos - p)
        local l = mag(d)
        if not hat and math.abs(l - r) < 0.55 and self.h.f:hoehe() < 0.35 then
            hat = true
            kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP * 0.5, if l > 0.1 then d / l else v3(0, 0, 1))
        end
    end
end

-- Feuer läuft vom Rand zur Mitte
function B:welle(dauer)
    local act, t, hat, m = tat("pflanzen", { name = "welle" }), 0, false, kern.mitte
    kern.gefahr(dauer, function(x, v) return math.abs(dist(x, m) - W.ring_radius(17, 1.6, (t + v) / dauer)) < 0.65 end)
    kern.merke("welle", "schlag")
    W.klang("welle", m, { range = 120 })
    W.ring(m, 17, 1.6, dauer, JADEHELL, 1.1)
    while t < dauer do
        local dt = time.dt
        t += dt
        local r = W.ring_radius(17, 1.6, t / dauer)
        local n = 10 + r * 1.5
        for _ = 1, math.floor(n) do
            local w = rand(0, 360)
            fx:burst {
                kind = "flames",
                pos = m + dir_of(w) * (r + rand(0, 0.5)) + UP * 0.08,
                count = 1,
                vel = UP * 1.9 - dir_of(w) * 1.6,
                spread = 0.4,
                size = 0.62,
                grow = 0.6,
                life = 0.55,
                color = W.jade,
            }
        end
        local d = flat(self.h.e.pos - m)
        local l = mag(d)
        if not hat and math.abs(l - r) < 0.5 and self.h.f:hoehe() < 0.45 then
            hat = true
            kern.treffen(self.h.f, self.f, act, self.h.e.pos + UP * 0.5, if l > 0.1 then -d / l else v3(0, 0, 1))
        end
        wait(0)
    end
    W.flamme(m, 60, 0.9, v3(1.4, 0.1, 1.4), 5)
    W.licht(m + UP, { 0.3, 1, 0.65 }, 220, 0.5, 20)
end

return B
