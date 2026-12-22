-- Die Klamm, der Drache zieht über den Helden hinweg, dem Lauf des Flusses nach.
local P = require("klamm/stand")
local K = require("kamera")
local himmel, wanderung = require("himmel"), require("wanderung")
local mag = vector.magnitude

-- Bahn: Abstand zum Helden den Fluss entlang, Höhe, Tempo
local BAHN = {
    { 190, 96, 0.8 },
    { 110, 52, 0.9 },
    { 52, 21, 1 },
    { 18, 11, 1 },
    { -12, 8.6, 1 },
    { -36, 11, 0.94 },
    { -60, 19, 0.8 },
    { -84, 40, 0.65 },
    { -120, 74, 0.6 },
    { -210, 120, 0.7 },
}

-- Der Luftzug reißt Laub mit und drückt das Wasser
local function luftzug(h)
    for _ = 1, 26 do
        local p = h.e.pos + v3(rand(-7, 9), rand(0.2, 5), rand(-4, 10))
        fx:burst {
            kind = "brocken",
            pos = p,
            count = 5,
            area = v3(3, 1.5, 3),
            vel = v3(0, 0.6, -13),
            spread = 3.5,
            size = rand(0.012, 0.03),
            life = 2.2,
            gravity = 1.4,
            drag = 0.9,
            wind = 1,
            color = { 0.20, 0.17, 0.05, 1 },
        }
        fx:burst {
            kind = "staub",
            pos = p,
            count = 1,
            area = v3(4, 1, 4),
            vel = v3(0, 0.4, -9),
            spread = 2,
            size = 0.5,
            grow = 4,
            life = 1.6,
            drag = 1.2,
            color = { 0.6, 0.6, 0.55, 0.05 },
        }
        wait(0.045)
    end
end

-- Der Held sieht ihm nach, der Blick hebt sich mit
local function nachsehen(h, d)
    local da = false
    while d.e.alive and d.p do
        local a = d.p[1] - h.e.pos
        if mag(a) < 60 then h.e:look(d.p[1]) end
        -- Der Blick hebt sich mit, solange der Spieler die Kamera nicht selbst führt
        if a.z < 6 and a.z > -95 and mag(a) < 110 and math.abs(input.look_x) + math.abs(input.look_y) < 0.4 then
            K.pitch = damp(K.pitch, -13, 2.6, time.dt)
            P.hob = true
        elseif P.hob and a.z <= -95 then
            K.pitch = damp(K.pitch, 7, 1.4, time.dt)
        end
        if not da and mag(a) < 40 then
            da = true
            h.e:flinch(v3(0, -0.6, -1.4))
            go(luftzug, h)
        end
        wait(0)
    end
    h.e:look(nil)
end

-- Von hinten über den Spieler. o.v = Tempo in m/s
return function(o)
    local h, v, w = P.h, o.v or 66, {}
    local z = h.e.pos.z
    for i, k in BAHN do
        w[i] = {
            v3(wanderung.fluss_x(math.min(z + k[1], 70)) + (if i > 7 then (i - 7) * 9 else 0), k[2], z + k[1]),
            v * k[3],
        }
    end
    local d = himmel.regie { was = "vorbei", ort = h.e.pos + UP, richtung = v3(0, 0, -1), v = v, weg = w }
    go(nachsehen, h, d)
end
