-- Orun, Griff: den Helden halten, Blitz durch ihn leiten, ihn fortschleudern oder loslassen.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local tat = O.tat
local B = {}

function B:halten_griff()
    local h = self.h
    h:setze("gegriffen", "gegriffen", { fade = 0.08, hold = true })
    h.f.unverwundbar = 0
    h.e.solid = false
    h.haelt = false
    W.klang("held_schmerz", h.e.pos)
    W.halt(0.09)
    W.beben(0.6)
    self.weite = 0.6
    self:clip_an("z_griff_halten", { fade = 0.12 })
    while self.hat do
        local p = self.e:bone("hand_l")
        h.e.pos = v3(p.x, p.y - 1.42, p.z)
        h.e.yaw = yaw_to(p, self.e.pos)
        h.e.vel, h.e.jump = v3(), 0
        if rand() < time.dt * 14 then W.knistern(p, h.e.pos + UP * rand(0.3, 1.5), 0.7) end
        wait(0)
    end
    self.weite = 0
    self:bis("frei")
end

-- Blitz durch den Gegriffenen: Teil des Schadens, der Rest kommt beim Aufprall
function B:entladung(k)
    local h = self.h
    h.f.unverwundbar = 0
    local a = tat("z_griff", { name = "griff_blitz", art = "leicht" })
    a.schaden *= k
    kern.treffen(h.f, self.f, a, h.e.pos + UP, dir_of(self.e.yaw))
    if h.f:tot() then
        self.hat = false
        h.e.solid = true
    end
end

function B:loslassen(wurf)
    local h = self.h
    h.e.solid = true
    if h.f:tot() then return end
    h.zustand = "gegriffen_offen"
    if wurf then
        h.f.unverwundbar = 0
        local a = tat("z_griff", { name = "griff_wurf", art = "schleudern", wurf = 10 })
        a.schaden *= 0.45
        h.e.yaw = self.e.yaw + 180
        kern.treffen(h.f, self.f, a, h.e.pos + UP, dir_of(self.e.yaw))
    else
        h.f.unverwundbar = 0.6
        h:loese(0.2)
    end
end

return B
