-- Orun, zweite Gestalt: was die Angriffe über die Klinge hinaus tun. TUN[clip][zeichen] = f(b, angriff, wert)
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local JADEHELL = O.JADEHELL
local boden = O.boden
local TUN = {}

local function funkeln(b)
    local a, s = b.e:blade()
    W.knistern(a, s, 1.4)
    W.knistern(s, s + v3(rand(-1, 1), rand(-1, 1), rand(-1, 1)), 1)
end

TUN.z_hieb1 = { an = funkeln }
TUN.z_hieb2 = { an = funkeln }

TUN.z_kralle = {
    kralle = function(b, a)
        b.f:scharf(a)
        b.krallt = true
        W.klang("glefe_schwung", b.e.pos, { pitch = 1.3 })
    end,
    aus = function(b) b.krallt = false end,
}

TUN.z_griff = {
    greifen = function(b, a)
        b.f:scharf(a)
        b.krallt = true
        W.klang("orun_laut", b.e.pos, { pitch = 0.9, range = 70 })
    end,
    aus = function(b) b.krallt = false end,
}

TUN.z_griff_halten = {
    blitz = function(b)
        local p = b.e:bone("hand_l")
        if b.hat then
            W.blitz(boden(p), 0.45)
            b:entladung(0.55)
        end
    end,
    werfen = function(b)
        if b.hat then
            b.hat = false
            b:loslassen(true)
        end
    end,
}

TUN.z_dash = {
    weg_rauch = function(b)
        local e = b.e
        W.rauch(e.pos + UP * 2.2, 46)
        W.klang("jadefeuer_stoss", e.pos, { pitch = 1.2, range = 80 })
        e.visible, e.hurtable, e.solid = false, false, false
        if b.waffe then b.waffe.visible = false end
        b.dash = { t = 0, d = rand(0.42, 0.75), von = e.pos }
        e.clip_speed = 0
    end,
    aufschlag = function(b)
        local p = b:spitze()
        W.einschlag(p, 1.05, true)
        W.klang("glefe_schlag", p, { pitch = 1.1, range = 80 })
        kern.flaeche(b.f, { ort = p, radius = 1.5, act = b.act, hoehe = 0.5 })
    end,
}

TUN.z_wurf = {
    wurf = function(b)
        b:neben(function() b:werfen() end)
    end,
}

TUN.z_rueckruf = {
    ruf = function(b)
        if b.glefe then b:neben(function() b:rueckruf() end) end
    end,
    fang = function(b)
        b:waffe_da()
        local a, s = b.e:blade()
        W.licht(s, { 0.4, 1, 0.75 }, 160, 0.3, 14)
        W.klang("ruestung", b.e.pos)
    end,
}

TUN.z_schrei = {
    schrei = function(b)
        W.klang("orun_bruellen", b.e.pos, { range = 120 })
        W.beben(0.9, b.e.pos)
        W.ring(boden(b.e.pos), 1, 8, 0.6, JADEHELL, 1)
        W.glut(b.e.pos + UP * 2.5, 50, 6)
    end,
}

TUN.z_nova = {
    sammeln = function(b)
        b:neben(function() b:nova() end)
    end,
    aufschlag = function(b) b.nova_jetzt = true end,
}

return TUN
