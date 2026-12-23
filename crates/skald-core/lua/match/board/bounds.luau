-- Anzeige am Rand der Karte: davor eine Linie auf dem Boden, dahinter die Zeit und der Weg zurück.
local bounds = require("skald/match/bounds")

return function(B)
    local L, text, with = B.look, B.text, B.with
    local NEAR, STEP = 14, 2 -- Meter: ab wann man die Linie sieht, und die Länge ihrer Stücke

    local function floor(x, z, y)
        local h = world:ground(x, z)
        -- In Häusern und Hallen zählt der Boden, auf dem man steht
        return v3(x, (if math.abs(h - y) < 5 then h else y) + 0.06, z)
    end
    -- Ein Stück des Rands: Pfosten und eine Linie dazwischen, nur wo nichts davorsteht
    local function line(a, b, p, long)
        local last
        local own = p.s.ride and p.s.ride.e or p.e
        for i = 0, long do
            local at = a + (b - a) * (i / long)
            local pos = floor(at.x, at.z, p.e.pos.y)
            local k = 1 - dist(pos, p.e.pos) / (NEAR + 4)
            local from = B.cam.pos
            local d = pos + v3(0, 0.3, 0) - from
            local x, y, _, ahead = B.project(pos)
            local free = k > 0 and ahead and not world:ray(from, d, vector.magnitude(d), own)
            if free then
                local tx, ty = B.project(pos + v3(0, 0.9, 0))
                local c = with(L.bad, 0.75 * k)
                ui:line(x, y, tx, ty, 2.5, c)
                if last then ui:line(last[1], last[2], x, y, 3, c) end
            end
            last = if free then { x, y } else nil
        end
    end
    local function fence(g, p)
        local a, pos = g.cfg.bounds.area, p.e.pos
        for _, side in { { 1, true }, { 2, false }, { 3, true }, { 4, false } } do
            local at, along = a[side[1]], side[2]
            if math.abs((if along then pos.x else pos.z) - at) > NEAR then continue end
            local lo, hi = if along then a[2] else a[1], if along then a[4] else a[3]
            local mid = if along then pos.z else pos.x
            -- Auf ganze Stücke gerundet, damit die Pfosten stehen bleiben, wenn man geht
            local from = math.max(lo, lo + ((mid - NEAR - lo) // STEP) * STEP)
            local to = math.min(hi, from + NEAR * 2 + STEP)
            if to - from < 0.1 then continue end
            local function v(x) return if along then v3(at, 0, x) else v3(x, 0, at) end
            line(v(from), v(to), p, math.max(1, math.ceil((to - from) / STEP - 0.01)))
        end
    end
    function B.bounds(g, p)
        local b = g.cfg.bounds
        if #b.area == 0 or not p.alive or g.s.phase == "over" then return end
        fence(g, p)
        if not p.out or not bounds.past(g.cfg, p.e.pos) then return end
        local over = p.out <= 0
        -- Je weniger Zeit, desto röter der Rand des Bilds
        local k = (if over then 0.8 + 0.2 * math.sin(time.now * 9) else 1 - p.out / math.max(b.seconds, 0.1)) * 0.6
        local c, none = { 0.5, 0.02, 0, k }, { 0.5, 0.02, 0, 0 }
        ui:gradient(0, 0, B.w, 220, c, none, true)
        ui:gradient(0, B.h - 220, B.w, 220, none, c, true)
        local x, y = B.w / 2, B.h * 0.26
        text(x, y, "Go back", 34, L.bad, 0.5, { shadow = 0.9 })
        if over then
            text(x, y + 46, "You are outside the area", 22, L.ink, 0.5)
        else
            text(x, y + 42, string.format("%.1f", p.out), 46, L.ink, 0.5, { number = true, shadow = 0.9 })
        end
        -- Pfeil um die Mitte: dort ist drinnen
        local home = bounds.inside(g.cfg, p.e.pos, 2)
        local a = math.rad(wrap(yaw_to(p.e.pos, home) - yaw_to(B.cam.pos, B.cam.target)))
        local cx, cy, r = B.w / 2, B.h / 2, 150
        local ux, uy = -math.sin(a), -math.cos(a)
        local tx, ty = cx + ux * (r + 22), cy + uy * (r + 22)
        for _, s in { -1, 1 } do
            ui:line(tx, ty, cx + ux * r - uy * 18 * s, cy + uy * r + ux * 18 * s, 5, L.ink)
        end
        text(cx + ux * (r - 26), cy + uy * (r - 26) - 9, `{math.ceil(dist(home, p.e.pos))} m`, 17, L.ink, 0.5)
    end
end
