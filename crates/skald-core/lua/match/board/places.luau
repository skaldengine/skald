-- Anzeige in der Welt: Ziele, Zeichen, Namen der eigenen Leute.
return function(B, tools)
    local L, text, with, diamond = B.look, B.text, B.with, tools.diamond
    -- Ziele in der Welt: Buchstabe, Ring für die Eroberung, Entfernung. Außerhalb des Bilds am Rand
    local function edge(pos)
        local cam, w = B.cam, B.w
        local x, y, _, ahead = B.project(pos)
        if ahead and x > 60 and x < w - 60 and y > 110 and y < B.h - 120 then return x, y, true end
        local d = pos - cam.pos
        local f = vector.normalize(cam.target - cam.pos)
        local r = vector.normalize(vector.cross(f, UP))
        local a, b = vector.dot(d, r), vector.dot(d, f)
        local k = clamp(a / math.max(math.abs(b), 1), -1, 1)
        if b < 0 then k = if a < 0 then -1 else 1 end
        return w / 2 + k * (w / 2 - 80), clamp(if ahead then y else B.h * 0.39, 130, B.h - 180), false
    end
    function B.marks(g, p)
        if not g.mode.marks or not g:opened() or g.s.phase == "warmup" then return end
        local cam = B.cam
        for _, m in g.mode.marks(g, p) do
            if m.mine then continue end
            local x, y, seen = edge(m.pos)
            local far = vector.magnitude(m.pos - cam.pos)
            local col = if m.side ~= "" then g:color(m.side) else L.ink
            local near = clamp((vector.magnitude(flat(m.pos - cam.pos)) - 2) / 4, 0.25, 1)
            -- In der Mitte des Bilds stört nichts beim Zielen
            local mid = math.sqrt((x - B.w / 2) ^ 2 + (y - B.h / 2) ^ 2)
            local a = near * clamp(mid / 160, 0.35, 1)
            local fill = if m.side ~= "" then col else { 0.05, 0.06, 0.07, 1 }
            diamond(x, y, 15, with(fill, 0.75 * a), with(L.ink, 0.85 * a))
            if m.k > 0 then
                ui:ring(x, y, 29, 4, 1, { 0, 0, 0, 0.45 * a })
                ui:ring(x, y, 29, 4, clamp(m.k, 0, 1), with(if m.by and m.by ~= "" then g:color(m.by) else L.ink, a))
            elseif m.busy and math.sin(time.now * 9) > 0 then
                ui:ring(x, y, 29, 2.5, 1, with(L.bad, a))
            end
            if m.icon then ui:icon(m.icon, x - 10, y - 10, 20, with(L.ink, a)) end
            if m.text then text(x, y - 11, m.text, 20, with(L.ink, a), 0.5, { number = true }) end
            if far > 6 then text(x, y + 28, `{math.floor(far)} m`, 14, with(L.ink, 0.75 * a), 0.5) end
        end
    end
    local PING = {
        go = { 0.55, 0.95, 0.60 }, danger = { 1, 0.6, 0.15 }, enemy = { 1, 0.26, 0.18 }, item = { 0.55, 0.78, 1 },
    }
    local hues = require("skald/match/hues")
    -- Wer Farben schlecht unterscheidet, bekommt andere und dazu ein Zeichen
    local function ping(kind)
        if hues.mode() == "game" then return PING[kind] or PING.go, nil end
        if kind == "item" then return L.ink, nil end
        if kind == "enemy" or kind == "danger" then return L.bad, "!" end
        return L.good, nil
    end
    function B.pings(g, p)
        local cam = B.cam
        for _, m in g.s.pings do
            if m.team ~= p.team then continue end
            local x, y = edge(m.pos + v3(0, 0.3, 0))
            local t = time.now - m.at
            local c, sign = ping(m.kind)
            local a = clamp(m.till - time.now, 0, 1)
            if t < 0.6 then ui:ring(x, y, 12 + t * 70, 3, 1, with(c, 1 - t / 0.6)) end
            diamond(x, y, 8, with(c, 0.95 * a), { 0, 0, 0, 0.5 * a })
            if sign then text(x, y - 32, sign, 20, with(c, a), 0.5) end
            text(x, y + 16, `{math.floor(vector.magnitude(m.pos - cam.pos))} m`, 14, with(c, a), 0.5)
        end
        -- Namen der eigenen Leute. Wer nicht mitspielt, liest alle
        for _, q in g.players do
            local own = g.viewer or p.team ~= "" and q.team == p.team
            if q ~= p and q.alive and q.e.alive and own then
                local x, y, seen = B.project(q.e.smooth_pos + v3(0, 2.05, 0))
                if seen then
                    local d = vector.magnitude(q.e.pos - cam.pos)
                    -- Weit weg nur noch blass, bei vielen Leuten stünde sonst alles voll
                    local a = clamp(1.4 - d / 45, if d < 90 then 0.3 else 0.12, 0.9)
                    text(x, y - 18, q.name, 15, with(g:color(g:side(q)), a), 0.5)
                end
            end
        end
    end
end
