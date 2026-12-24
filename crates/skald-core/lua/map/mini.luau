-- Die Karte zeichnen: ein Ausschnitt mit Nebel und allem, was darauf steht. Und die kleine runde in der Ecke.
local U = require("skald/ui")
local M = require("skald/motion")
local Q = require("skald/quests")
local C = U.color

return function(X)
    -- Alles, was auf der Karte steht: { pos, icon, color, name, far = klebt am Rand, turn }
    local function marks()
        local out = {}
        for _, p in X.places() do
            table.insert(out, { pos = p.pos, icon = p.icon, color = C.text, name = p.name })
        end
        for _, m in Q.marks do
            local thing = type(m.pos) == "userdata"
            if thing and not m.pos.alive then continue end
            local pos = if thing then m.pos.pos else m.pos
            table.insert(out, { pos = pos, icon = m.icon or "dot", color = m.color or C.text, name = m.name })
        end
        for _, t in Q.targets() do
            table.insert(out, { pos = t.pos, icon = "quest", color = C.accent, far = true })
        end
        if Q.way then table.insert(out, { pos = Q.way, icon = "pin", color = { 0.62, 0.82, 1, 1 }, far = true }) end
        local e = X.who()
        if e then table.insert(out, { pos = e.pos, icon = "arrow", color = { 1, 1, 1, 1 }, turn = -e.yaw }) end
        return out
    end
    -- Ausschnitt `uv` = { links, oben, rechts, unten } in den Kasten. o: round, icon (Größe), names
    function X.paint(x, y, w, h, uv, o)
        local r = if o.round then w / 2 else 3
        local look = { uv = uv, radius = r }
        ui:image(X.image(), x, y, w, h, look)
        local veil = X.veil()
        if veil then ui:image(veil, x, y, w, h, look) end
        local cx, cy = x + w / 2, y + h / 2
        for _, m in marks() do
            local u, v = X.uv(m.pos)
            local px = x + (u - uv[1]) / (uv[3] - uv[1]) * w
            local py = y + (v - uv[2]) / (uv[4] - uv[2]) * h
            local out
            if o.round then
                local far = math.sqrt((px - cx) ^ 2 + (py - cy) ^ 2) / (r - 10)
                out = far > 1
                if out then px, py = cx + (px - cx) / far, cy + (py - cy) / far end
            else
                out = px < x or py < y or px > x + w or py > y + h
                px, py = clamp(px, x + 8, x + w - 8), clamp(py, y + 8, y + h - 8)
            end
            if out and not m.far then continue end
            local s = o.icon * (if m.icon == "pin" then 1.2 else 1)
            -- Die Spitze der Nadel steht auf der Stelle
            local up = if m.icon == "pin" then s * 0.42 else 0
            ui:push({ pivot = { px, py }, turn = m.turn or 0 })
            ui:icon(m.icon, px - s / 2, py - s / 2 - up, s, m.color, 1)
            ui:pop()
            if o.names and m.name then
                ui:label(px, py + s / 2 + 3, m.name, { style = "small", size = 13, align = 0.5, shadow = 1 })
            end
        end
    end
    on_draw(function()
        local o = X.mini
        local e = o.on and X.has() and X.who()
        local a = M.spring("map.mini", if e and not U.busy() then 1 else 0, 10, 0) * world.fade
        if not e or a < 0.01 then return end
        local d, s = X.desc(), o.size
        local sx, sz = d.to[1] - d.from[1], d.to[2] - d.from[2]
        -- Am Rand der Karte bleibt der Ausschnitt stehen, und die Figur geht aus der Mitte
        local span = math.min(o.span, sx, sz) / 2
        local hu, hv = span / sx, span / sz
        local u, v = X.uv(e.pos)
        u, v = clamp(u, hu, 1 - hu), clamp(v, hv, 1 - hv)
        local x, y = U.corner(o.corner, s, s, 54)
        ui:push({ alpha = a })
        X.paint(x, y, s, s, { u - hu, v - hv, u + hu, v + hv }, { round = true, icon = 17 })
        ui:ring(x + s / 2, y + s / 2, s / 2 + 1, 2.5, 1, U.faded(C.accent, 0.55))
        local north = { style = "caption", size = 13, align = 0.5, spacing = 0, shadow = 1 }
        ui:label(x + s / 2, y - 20, tr("compass.N", nil, "N"), north)
        ui:pop()
    end, 21)
end
