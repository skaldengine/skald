-- Wirkung, Teilchen: Funken, Staub, Steine, Flammen, Glut, Rauch.
local W = require("wirkung/stand")

function W.funken(p, r, n, farbe)
    fx:burst {
        kind = "sparks",
        pos = p,
        count = n or 30,
        vel = r * 5 + UP * 2,
        spread = 5,
        size = 0.012,
        life = 0.42,
        gravity = 13,
        drag = 1.2,
        color = farbe or { 6, 3.4, 1.3, 1 },
    }
end

function W.staub(p, n, gr, k)
    fx:burst {
        kind = "dust",
        pos = p + UP * 0.12,
        count = n,
        area = v3(0.3, 0.05, 0.3),
        vel = UP * 0.7,
        spread = k or 1.6,
        size = gr or 0.22,
        grow = 5,
        life = 1.5,
        drag = 2.6,
        color = { 0.26, 0.265, 0.255, 0.13 },
    }
end

function W.steine(p, n, k)
    fx:burst {
        kind = "chunks",
        pos = p + UP * 0.1,
        count = n,
        area = v3(0.3, 0.05, 0.3),
        vel = UP * (k or 5),
        spread = (k or 5) * 0.75,
        size = 0.035,
        life = 1.5,
        gravity = 17,
        drag = 0.25,
        color = { 0.20, 0.20, 0.19, 1 },
    }
end

function W.flamme(p, n, gr, area, hoch)
    fx:burst {
        kind = "flames",
        pos = p,
        count = n,
        area = area or v3(0.2, 0.05, 0.2),
        vel = UP * (hoch or 1.6),
        spread = 0.6,
        size = gr or 0.42,
        grow = 0.7,
        life = 0.75,
        drag = 0.8,
        color = W.jade,
    }
end

function W.glut(p, n, k)
    fx:burst {
        kind = "cinders",
        pos = p,
        count = n,
        area = v3(0.5, 0.3, 0.5),
        vel = UP * 1.4,
        spread = k or 2.2,
        size = 0.013,
        life = 1.9,
        gravity = -0.5,
        drag = 1.6,
        wind = 0.4,
        color = { 1.4, 7, 4, 1 },
    }
end

function W.rauch(p, n)
    fx:burst {
        kind = "dust",
        pos = p,
        count = n,
        area = v3(0.7, 1.6, 0.7),
        vel = UP * 0.8,
        spread = 2.4,
        size = 0.55,
        grow = 3.4,
        life = 1.3,
        drag = 2.2,
        color = { 0.10, 0.34, 0.24, 0.24 },
    }
    local b = v3(p.x, world:ground(p.x, p.z) + 0.25, p.z)
    -- Die Flammen schießen vom Boden hoch, in der Luft hängende sähen aus wie Tropfen
    fx:burst {
        kind = "flames",
        pos = b,
        count = n,
        area = v3(0.55, 0.15, 0.55),
        vel = UP * 4.4,
        spread = 0.9,
        size = 0.85,
        grow = 0.5,
        life = 0.5,
        drag = 1.4,
        color = W.jade,
    }
    W.glut(p, math.floor(n * 0.6), 3)
end

return W
