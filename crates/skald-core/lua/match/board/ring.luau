-- Anzeige zum schrumpfenden Kreis: seine Wand, wo man ihr nahe ist, eine kleine Karte mit diesem und dem nächsten
-- Kreis, wie lange es noch dauert und der Weg hinein. Dazu, wie viele bei „Last one standing“ noch stehen.
local ring = require("skald/match/ring")
local look = { wall = { 0.45, 0.72, 1.0, 1 }, next = { 0.96, 0.97, 1.0, 1 }, near = 45, size = 78 }

return function(B, tools)
    local L, text, with, plate = B.look, B.text, B.with, tools.plate
    -- Größe der Karte, Farben und ab wie vielen Metern man die Wand sieht. Größe 0 = keine Karte
    L.ring = look
    -- Die Wand: senkrechte Striche, die oben ausgehen, auf festen Winkeln, damit sie stehen bleiben, wenn man geht
    local function wall(p, mid, r)
        local pos, from = p.e.pos, B.cam.pos
        local gap = dist(pos, mid) - r
        if math.abs(gap) > look.near or r < 1 then return end
        local way = flat(pos - mid)
        local here = if vector.magnitude(way) > 0.1 then math.atan2(way.x, way.z) else 0
        local step = math.pi * 2 / math.max(12, math.floor(math.pi * 2 * r / 3))
        local wide = math.min(math.ceil(look.near / math.max(r * step, 0.1)), math.floor(math.pi / step))
        local first = math.floor(here / step + 0.5)
        local own = p.s.ride and p.s.ride.e or p.e
        for i = first - wide, first + wide do
            local a = i * step
            local x, z = mid.x + math.sin(a) * r, mid.z + math.cos(a) * r
            local k = 1 - dist(v3(x, 0, z), pos) / look.near
            if k <= 0 then continue end
            local h = world:ground(x, z)
            local foot = v3(x, if math.abs(h - pos.y) < 12 then h else pos.y, z)
            local x0, y0, _, ahead = B.project(foot + v3(0, 0.1, 0))
            local x1, y1, _, above = B.project(foot + v3(0, 3.4, 0))
            if not ahead or not above then continue end
            local d = foot + v3(0, 1.2, 0) - from
            if world:ray(from, d, vector.magnitude(d), own) then continue end
            local xm, ym = (x0 + x1) / 2, (y0 + y1) / 2
            ui:line(x0, y0, xm, ym, 2.6, with(look.wall, 0.7 * k))
            ui:line(xm, ym, x1, y1, 1.8, with(look.wall, 0.3 * k))
        end
    end
    -- Oben links, Norden oben. Sie zeigt nie mehr als den Kreis von jetzt und ein wenig darum
    local function map(g, p, s, mid, r)
        local size = look.size
        if size <= 0 then return end
        local x, y = L.edge + size, L.edge + size
        local span = math.max(r, s.r0 * 0.35, 8) * 1.12
        local out = flat(p.e.pos - mid)
        local far = vector.magnitude(out)
        -- Wer weit draußen ist, soll sich trotzdem darauf finden
        span = math.max(span, math.min(far * 1.1, span * 2.2))
        local k = size / span
        ui:ring(x, y, size + 3, size + 3, 1, { 0.02, 0.025, 0.03, 0.5 })
        ui:ring(x, y, r * k, 2.4, 1, look.wall)
        if s.i <= #g.cfg.ring and s.r1 < s.r0 then
            local at = flat(s.to - mid) * k
            ui:ring(x + at.x, y + at.z, math.max(s.r1 * k, 2), 2, 1, with(look.next, 0.85))
        end
        for _, q in g.players do
            if q == p or p.team == "" or q.team ~= p.team or not q.alive or not q.e.alive then continue end
            local at = flat(q.e.pos - mid) * k
            if vector.magnitude(at) < size then ui:ring(x + at.x, y + at.z, 3.4, 3.4, 1, g:color(q.team)) end
        end
        local at = out * math.min(k, (size - 5) / math.max(far, 0.1))
        local dir = dir_of(yaw_to(B.cam.pos, B.cam.target))
        local px, py = x + at.x, y + at.z
        ui:line(px, py, px + dir.x * 13, py + dir.z * 13, 2.4, L.ink)
        ui:ring(px, py, 4.4, 4.4, 1, if far > r then L.bad else L.ink)
        local t = if s.i > #g.cfg.ring
            then "Last circle"
            else `{if s.closing then "Closing" else "Closes in"} {tools.clock(s.left)}`
        text(x, y + size + 10, t, 17, if s.closing then look.wall else L.ink, 0.5, { shadow = 0.9 })
    end
    function B.ring(g, p)
        local s = g.s.ring
        if not s or not p.e.alive or g.s.phase == "over" or g.s.phase == "warmup" then return end
        local mid, r = ring.now(s)
        if p.alive then wall(p, mid, r) end
        map(g, p, s, mid, r)
        if not p.alive or g.s.phase ~= "live" then return end
        local out, gap = ring.past(g, p.e.pos), dist(p.e.pos, s.to) - s.r1
        if out then
            local a = 0.35 + 0.12 * math.sin(time.now * 6)
            local c, none = { 0.1, 0.2, 0.42, a }, { 0.1, 0.2, 0.42, 0 }
            ui:gradient(0, 0, 260, B.h, c, none, false)
            ui:gradient(B.w - 260, 0, 260, B.h, none, c, false)
            text(B.w / 2, B.h * 0.26, "Outside the circle", 30, L.bad, 0.5, { shadow = 0.9 })
        end
        if gap <= 0 or not out and not s.closing and s.left > 30 then return end
        -- Pfeil um die Mitte: dort geht es zum nächsten Kreis
        local a = math.rad(wrap(yaw_to(p.e.pos, s.to) - yaw_to(B.cam.pos, B.cam.target)))
        local cx, cy, far = B.w / 2, B.h / 2, 168
        local ux, uy = -math.sin(a), -math.cos(a)
        local tx, ty = cx + ux * (far + 16), cy + uy * (far + 16)
        for _, w in { -1, 1 } do
            ui:line(tx, ty, cx + ux * far - uy * 13 * w, cy + uy * far + ux * 13 * w, 4, look.wall)
        end
        text(cx + ux * (far - 24), cy + uy * (far - 24) - 8, `{math.ceil(gap)} m`, 16, look.wall, 0.5)
    end

    -- Neben der Uhr: wie viele Seiten noch stehen, und die eigenen Abschüsse
    function B.standing(g, p, cx, y)
        local m, w = g.s.mode, 120
        local function box(x, n, word)
            plate(x, y, w, 44, L.plate, 3)
            local v = `{n}`
            text(x + 14, y + 8, v, 30, L.ink, 0, { number = true })
            text(x + w - 12, y + 14, word, 15, L.dim, 1)
        end
        local n = if g.s.phase == "live" and m.of > 0 then m.standing else #g.sides(g)
        box(cx - 58 - w, n, if #g.cfg.teams > 0 then "squads left" else "left")
        box(cx + 58, p.kills, if p.kills == 1 then "kill" else "kills")
    end
end
