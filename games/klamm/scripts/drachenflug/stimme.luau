-- Drachenflug, Stimme: das Brüllen mit Maul, Kopf und Beben.
local M = require("drachenflug/kern")
local mag = vector.magnitude
local D = {}

-- Brüllen: Maul auf, Kopf hoch, Kopf und Hals beben. Kehrt sofort zurück.
function D:bruelle(dauer, o)
    o = o or {}
    dauer = dauer or 2.4
    if self.ruf then stop(self.ruf) end
    self.ruf = go(function()
        self.nick_ziel = 6
        wait(0.22)
        audio:play(
            "drache_bruellen",
            { pos = self.p[1], vol = o.vol or 1, pitch = self.art.stimme * rand(0.94, 1.04), range = 260 }
        )
        self.maul, self.nick_ziel = 1, if o.runter then -10 else 16
        local t = 0
        while t < dauer do
            local dt = time.dt
            t += dt
            local nah = clamp(1 - mag(cam.pos - self.p[1]) / 110, 0, 1)
            M.beben(nah * 0.55 * (1 - t / dauer * 0.6))
            if M.wirkung > 0 and rand() < dt * 26 then
                local p, r = self:kopf()
                fx:burst {
                    kind = "staub",
                    pos = p,
                    count = 1,
                    vel = r * 14,
                    spread = 2.2,
                    size = 0.3,
                    grow = 7,
                    life = 0.8,
                    drag = 2.4,
                    color = { 0.8, 0.85, 0.9, 0.045 },
                }
            end
            wait(0)
        end
        self.maul, self.nick_ziel = 0, 0
        self.ruf = nil
    end)
    return dauer + 0.22
end

return D
