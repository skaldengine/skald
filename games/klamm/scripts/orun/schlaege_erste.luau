-- Orun, erste Gestalt: was die Angriffe über die Klinge hinaus tun. TUN[clip][zeichen] = f(b, angriff, wert)
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local ANG = O.ANG
local JADEHELL = O.JADEHELL
local boden, tat = O.boden, O.tat
local TUN = {}

local function bogenwurf(b)
    if b.stufe == 2 and (b:abstand() > 3.6 or rand() < 0.35) then
        b:neben(function()
            wait(0.10)
            b:bogen()
        end)
    end
end

TUN.sense1 = { an = bogenwurf }
TUN.sense3 = { an = bogenwurf }

TUN.spalter = {
    aufschlag = function(b)
        local p = b:spitze()
        W.einschlag(p, 1.15, b.brennt)
        W.klang("glefe_schlag", p, { range = 80 })
        if b.stufe == 2 then
            for _, w in { -24, 0, 24 } do
                b:neben(function() b:riss(p, b.e.yaw + w) end)
            end
        end
    end,
}

TUN.stiel = {
    nah = function(b, a)
        W.klang("glefe_schwung", b.e.pos, { pitch = 1.2 })
        kern.merke("stiel", "schlag")
        if kern.flaeche(b.f, { ort = b:vorn(1.55), radius = 1.35, act = a, hoehe = 1.6 }) then W.beben(0.3) end
    end,
}

TUN.kehre = {
    dreh = function(b)
        b.drehrate = 620
        b.zielt = true
    end,
    dreh_aus = function(b) b.drehrate = 0 end,
}

TUN.sprung = {
    ab = function(b)
        local e = b.e
        local d = 1.10 / b.clip_tempo
        -- Er springt dorthin, wo der Held gleich ist, aber nie weiter als 14 m
        local z = b.h.e.pos + flat(b.h.e.vel) * 0.45
        local r = flat(z - e.pos)
        local l = mag(r)
        r = if l > 0.1 then r / l else dir_of(e.yaw)
        b.flug = { a = e.pos, z = e.pos + r * clamp(l - ANG.sprung.ziel, 0.5, 14), t = 0, d = d }
        e.jump = 19 * d / 2
        -- Über Felsen hinweg, ohne auf einem zu landen
        e.solid, e.sinks = false, true
        b.weite = 4.5
        W.staub(e.pos, 26, 0.4, 3.4)
        W.steine(e.pos, 12, 4)
        W.beben(0.6, e.pos)
        W.klang("orun_laut", e.pos, { range = 80 })
        W.warnkreis(boden(b:vorn(0) + (b.flug.z - b.flug.a) + r * 1.8), 2.3, d + 0.02)
    end,
    aufschlag = function(b)
        b.flug = nil
        b.e.solid, b.e.sinks = true, false
        b.weite = 0
        local p = b:spitze()
        W.einschlag(p, 1.6, b.brennt)
        W.klang("glefe_schlag", p, { pitch = 0.85, range = 90 })
        W.halt(0.05)
        local r = ANG.sprung.ring
        W.ring(p, r[1], r[2], r[3], if b.brennt then JADEHELL else { 0.75, 0.8, 0.78, 0.34 }, 1.0)
        b:neben(
            function()
                b:druckring(
                    p,
                    r[1],
                    r[2],
                    r[3],
                    tat("sprung", { name = "sprungring", schaden = r[4], art = "umwerfen" })
                )
            end
        )
    end,
}

TUN.ansturm = {
    los = function(b)
        W.staub(b.e.pos, 24, 0.36, 3.4)
        W.beben(0.4, b.e.pos)
        W.klang("orun_laut", b.e.pos, { pitch = 1.1, range = 80 })
    end,
}

TUN.wirbel = {
    schwung = function(b, a)
        b.runde = (b.runde or 0) + 1
        b.f:stumpf()
        a.hat = false
        b.f:scharf(a)
        W.klang("glefe_schwung", b.e.pos, { pitch = 1.15, range = 60 })
        W.staub(b.e.pos, 6, 0.3, 3)
    end,
}

TUN.wirbel_aus = {
    aufschlag = function(b)
        local p = b:spitze()
        W.einschlag(p, 1.3, true)
        W.klang("glefe_schlag", p, { range = 80 })
        kern.flaeche(b.f, {
            ort = p,
            radius = 2.4,
            act = tat("wirbel", { name = "wirbelschlag", schaden = ANG.wirbel.ende, art = "umwerfen" }),
            hoehe = 0.6,
        })
    end,
}

TUN.blitzruf = {
    laden = function(b) b:laden(0.65) end,
    blitz = function(b)
        local s = b:spitze_oben()
        fx:bolt {
            from = s + v3(rand(-2, 2), 30, rand(-2, 2)),
            to = s,
            color = { 8, 16, 13, 1 },
            width = 0.12,
            life = 0.4,
            jag = 1,
        }
        W.licht(s, { 0.55, 1, 0.88 }, 240, 0.35, 30)
        W.klang("blitz", s, { range = 100 })
        W.beben(0.7, s)
        b:neben(function() b:blitzruf() end)
    end,
}

TUN.pflanzen = {
    laden = function(b) b:laden(0.45) end,
    aufschlag = function(b)
        local p = b:spitze()
        W.einschlag(p, 1.5, true)
        W.klang("glefe_schlag", p, { pitch = 0.8, range = 90 })
    end,
    welle = function(b)
        b:neben(function()
            for i = 1, ANG.pflanzen.wellen do
                b:neben(function() b:welle(ANG.pflanzen.dauer) end)
                wait(1.25)
            end
        end)
    end,
}

TUN.entflammen = {
    schmerz = function(b) W.klang("orun_schmerz", b.e.pos, { range = 90 }) end,
    zuenden = function(b)
        W.klang("jadefeuer_stoss", b.e.pos, { range = 90 })
        b:laden(0.5)
    end,
    brennt = function(b)
        b.brennt = true
        b.feuer = 1
        local a, s = b.e:blade()
        for i = 0, 6 do
            W.flamme(lerp(a, s, i / 6), 9, 0.6, v3(0.12, 0.12, 0.12), 1.3)
        end
        W.licht(s, { 0.3, 1, 0.65 }, 300, 0.8, 30)
        W.blitzweiss = 0.35
        W.beben(0.8, b.e.pos)
    end,
    schrei = function(b)
        W.klang("orun_bruellen", b.e.pos, { range = 120 })
        W.beben(1.2, b.e.pos)
        W.ring(boden(b.e.pos), 1, 12, 0.7, JADEHELL, 1.4)
        W.glut(b.e.pos + UP * 2, 80, 6)
        -- Der Schrei schiebt den Helden fort, schadet aber nicht
        local d = b:abstand()
        if d < 8 and b.h.e.grounded then
            b:neben(function()
                local r = norm(flat(b.h.e.pos - b.e.pos) + v3(0, 0, 0.01))
                local t = 0
                while t < 0.4 do
                    t += time.dt
                    b.h.e.pos += r * (9 * (1 - t / 0.4) * time.dt)
                    wait(0)
                end
            end)
        end
    end,
}

return TUN
