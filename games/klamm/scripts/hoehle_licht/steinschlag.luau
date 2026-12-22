-- Der Ort, Steinschlag: Brocken brechen aus dem Rand der Öffnung, schlagen auf und vergehen.
local M = require("hoehle_licht/stand")
local S = {}
local mag = vector.magnitude

local OEFFNUNG = v3(18, 38, -11.5) -- Unterkante der Öffnung, wie in art/hoehle_form.py

function M.steinschlag(n, ziel)
    local arten = { "rock_moss_set_01_rock02", "rock_moss_set_01_rock04", "boulder_01", "hoehle_truemmer1" }
    audio:play("drache_knurren", { vol = 0.25, pitch = 0.45 })
    cam:shake(0.35)
    for i = 1, n or 6 do
        local a, r = rand(0, 6.28), rand(3.5, 7)
        local von = OEFFNUNG + v3(math.cos(a) * r, rand(-1, 3), math.sin(a) * r)
        local auf = if ziel and i == 1 then ziel else v3(rand(-13, 13), 0, rand(-13, 13))
        -- Nie vor die Kamera
        while mag(auf - flat(cam.pos)) < 7 do
            auf = v3(rand(-15, 15), 0, rand(-15, 15))
        end
        local g = rand(0.6, 1.35)
        local e = world:spawn({
            model = arten[math.floor(rand(1, #arten + 0.999))],
            pos = von,
            rot = { rand(0, 360), rand(0, 360), 0 },
            scale = g * 0.8,
            mass = 400 * g,
            collider = { shape = "sphere", size = { 0.55 * g } },
            tags = { "steinschlag" },
        })
        local t = math.sqrt(2 * (von.y - 0.5) / 9.81)
        e:push((flat(auf) - flat(von)) / t, v3(rand(-3, 3), rand(-3, 3), rand(-3, 3)))
        table.insert(M.brocken, { e = e, g = g, alt = 0, unten = false })
        for _ = 1, 2 do
            fx:burst({
                kind = "staub",
                pos = von,
                count = 10,
                area = { 0.8, 0.4, 0.8 },
                vel = -UP * 3,
                spread = 1,
                size = 0.7,
                grow = 3,
                life = 3,
                drag = 1,
                color = { 0.11, 0.115, 0.12, 0.25 },
            })
        end
        wait(rand(0.05, 0.35))
    end
end

local function aufschlag(p)
    fx:burst({
        kind = "staub",
        pos = p + UP * 0.2,
        count = 34,
        area = { 0.9, 0.2, 0.9 },
        vel = UP * 1.0,
        spread = 3.4,
        size = 0.4,
        grow = 3.2,
        life = 2.2,
        drag = 2.0,
        color = { 0.10, 0.098, 0.092, 0.20 },
    })
    fx:burst({
        kind = "brocken",
        pos = p + UP * 0.3,
        count = 22,
        vel = UP * 3.5,
        spread = 3.2,
        size = 0.06,
        life = 1.5,
        gravity = 9.8,
        drag = 0.2,
        color = { 0.28, 0.29, 0.31, 1 },
    })
end

function S.update(dt)
    for i = #M.brocken, 1, -1 do
        local b = M.brocken[i]
        b.alt += dt
        local q = b.e.pos
        if not b.unten and q.y < 0.9 * b.g + 0.15 then
            b.unten = true
            cam:shake(0.3 * b.g)
            audio:play("stein_faellt", { pos = q, vol = 0.7, pitch = 0.8, range = 60 })
            aufschlag(flat(q))
            if M.aufprall then M.aufprall(q, b.g) end
        end
        if b.alt > 7 then b.e.dissolve = math.min((b.alt - 7) / 1.2, 1) end
        if b.alt > 8.3 then
            b.e:remove()
            table.remove(M.brocken, i)
        end
    end
end

return S
