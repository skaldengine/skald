-- Orun, letztes Aufbäumen: sammelt den Blitz der ganzen Höhle, nur die Bannkreise schützen.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local boden, tat = O.boden, O.tat
local B = {}

-- Drei goldene Bannkreise leuchten auf. Wer in einem steht, übersteht den Schlag
function B:nova()
    emit("orun_nova", { b = self })
    self.nova_jetzt = false
    self.weite = 5
    local kreise, w0, m = {}, rand(0, 360), kern.mitte
    -- Einer liegt immer in Reichweite
    local w1 = if mag(flat(self.h.e.pos)) > 1 then yaw_to(m, self.h.e.pos) + rand(-35, 35) else w0
    for i = 0, 2 do
        local p = boden(m + dir_of(w1 + i * 120) * (8.5 + i % 2))
        local z =
            W.zeichen("runen", p, rand(0, 360), 2.4, 99, { glut = 1.6, wachs = 0.5, halt = true, farbe = "bannrunen" })
        table.insert(kreise, { p = p, z = z })
        W.ring(p, 0.2, 2.6, 0.5, { 5, 3.6, 1.5, 0.9 }, 0.5)
        table.insert(self.sachen, z.e)
        local l = world:spawn {
            name = "bann" .. i,
            pos = p + UP * 1.2,
            light = { pos = { 0, 0, 0 }, color = { 1, 0.76, 0.4 }, power = 34, range = 9, radius = 0.4 },
        }
        self:merken(l)
        kreise[i + 1].l = l
    end
    self.kreise = kreise
    W.klang("orun_gesang", nil, { vol = 0.7 })
    W.warnkreis(m, 17.5, 4.1, { 0.30, 1.9, 1.1, 0.35 })
    local t = 0
    while not self.nova_jetzt and t < 9 do
        local dt = time.dt
        t += dt
        local z = self.e.pos + UP * 2.6
        for _ = 1, 5 do
            local d = dir_of(rand(0, 360))
            fx:burst {
                kind = "cinders",
                pos = z + d * rand(5, 10) + UP * rand(-2, 3),
                count = 1,
                vel = -d * 8,
                spread = 0.4,
                size = 0.02,
                life = 0.9,
                drag = 0,
                color = { 1.6, 8, 5, 1 },
            }
        end
        if rand() < dt * (4 + 6 * t) then
            local d = dir_of(rand(0, 360))
            W.knistern(z, z + d * rand(1.5, 4) + UP * rand(-2, 2), 2.4)
        end
        for _, k in kreise do
            if rand() < dt * 26 then
                fx:burst {
                    kind = "cinders",
                    pos = k.p + dir_of(rand(0, 360)) * 2.3 + UP * 0.05,
                    count = 1,
                    vel = UP * 1.5,
                    spread = 0.1,
                    size = 0.012,
                    life = 1.1,
                    gravity = -0.4,
                    color = { 7, 4.8, 2, 1 },
                }
            end
        end
        W.beben(0.05 + 0.03 * t)
        self.lampe_plus = 40 * t
        wait(0)
    end
    self.lampe_plus = 0
    self.weite = 0
    local sicher = false
    for _, k in kreise do
        if dist(k.p, self.h.e.pos) < 2.45 then
            sicher = true
            W.ring(k.p, 2.5, 3.2, 0.8, { 7, 5, 2.2, 1 }, 0.4)
            W.funken(self.h.e.pos + UP * 1.4, UP, 60, { 8, 6, 3, 1 })
        end
    end
    kern.merke("nova", "schlag")
    W.blitzweiss = 1
    W.beben(2)
    W.klang("blitz", nil, { vol = 1 })
    W.klang("jadefeuer_stoss", nil, { pitch = 0.7 })
    W.ring(boden(self.e.pos), 0.5, 19, 0.8, { 4, 14, 9, 1 }, 2.4)
    W.einschlag(boden(self.e.pos), 2, true)
    for i = 0, 7 do
        local d = dir_of(i * 45 + rand(-15, 15))
        W.blitz(boden(m + d * rand(5, 16)), 0.7)
    end
    for i = 1, 60 do
        local d = dir_of(rand(0, 360))
        W.flamme(m + d * rand(1, 17), 2, 0.8, v3(0.4, 0.1, 0.4), 4)
    end
    if not sicher then
        self.h.f.unverwundbar = 0
        kern.treffen(
            self.h.f,
            self.f,
            tat("nova", { unblockbar = true, wurf = 11 }),
            self.h.e.pos + UP,
            norm(flat(self.h.e.pos - self.e.pos) + v3(0, 0, 0.01))
        )
    else
        kern.merke("nova", "daneben")
    end
    wait(0.8)
    for _, k in kreise do
        k.z.halt = nil
        k.z.t = 0
        k.z.d = 1.2
        if k.l.alive then k.l:remove() end
    end
end

return B
