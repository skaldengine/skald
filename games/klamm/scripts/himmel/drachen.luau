-- Himmel, Drachen für die Regie: erschaffen, verschwinden lassen, Feuerstrahl.
local flug, wurm = require("drachenflug"), require("lindwurm")
local A = {}

function A.schlange(o)
    return flug.neu(
        world:spawn { name = o.name or "drache", character = "drache", glow = 1, pos = { 0, 400, 0 } },
        { v = o.v or 50, saat = o.saat }
    )
end

function A.fluegler(o)
    return wurm.neu(
        world:spawn { name = o.name or "lindwurm", character = "lindwurm", glow = 1, pos = { 0, 400, 0 } },
        { v = o.v or 26, saat = o.saat }
    )
end

function A.neu(o)
    if o.art == "lindwurm" then return A.fluegler(o) end
    return A.schlange(o)
end

-- Nach der letzten Bahn verschwindet er, `danach` wird gerufen
function A.abgang(d, o)
    d.nachschub = function()
        d.nachschub = nil
        go(function()
            while d:rest() > 4 do
                wait(0)
            end
            if o.danach then o.danach(d) end
            if not o.bleibt then flug.weg(d) end
        end)
    end
end

A.JADE, A.GLUT = { 0.45, 3.4, 1.9 }, { 4.6, 1.6, 0.35 }

-- Feuerstrahl: heller Kern, der sich zu Rauch ausdehnt, darin Funken. p = Ort, ri = Richtung, n = Zahl, f = Farbe,
-- g = Größe, v = Tempo
function A.strahl(p, ri, n, f, g, v)
    fx:burst {
        kind = "dust",
        pos = p,
        count = n,
        vel = ri * v,
        spread = v * 0.05,
        size = 0.15 * g,
        grow = 7,
        life = 0.46,
        drag = 0.5,
        color = { f[1] * 0.9, f[2] * 0.9, f[3] * 0.9, 0.22 },
    }
    fx:burst {
        kind = "dust",
        pos = p + ri * 1.2,
        count = math.ceil(n * 0.5),
        vel = ri * v * 0.8,
        spread = v * 0.09,
        size = 0.42 * g,
        grow = 3.6,
        life = 0.62,
        drag = 1.0,
        gravity = -2.5,
        color = { f[1] * 0.16, f[2] * 0.16, f[3] * 0.16, 0.07 },
    }
    fx:burst {
        kind = "cinders",
        pos = p + ri * 0.8,
        count = math.ceil(n * 0.6),
        vel = ri * v * 0.85,
        spread = v * 0.15,
        size = 0.014 * g,
        life = 1.1,
        drag = 0.8,
        gravity = -1,
        color = { f[1] * 1.3, f[2] * 1.3, f[3] * 1.3, 1 },
    }
end

return A
