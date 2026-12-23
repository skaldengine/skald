-- Die Bilder eines geteilten Bildschirms, für Anzeigen, die in jedem davon stehen. Ohne Teilung ist es genau eines.
--   panes.each(function(v) ui:label(v.x + v.w / 2, v.y + 40, "Ready", { align = 0.5 }) end)
local P = {}

-- Je Bild: n, cam, x, y, w, h in den Einheiten von `ui`
function P.all()
    local out = {}
    for n = 1, cam.views do
        local x, y, w, h = ui:view(n)
        out[n] = { n = n, cam = cam:view(n), x = x, y = y, w = w, h = h }
    end
    return out
end
-- In einem Bild zeichnen, ohne in das nächste zu ragen
function P.inside(n, f)
    local x, y, w, h = ui:view(n)
    local v = { n = n, cam = cam:view(n), x = x, y = y, w = w, h = h }
    if cam.views == 1 then return f(v) end
    ui:clip(x, y, w, h)
    f(v)
    ui:pop()
end
function P.each(f)
    for n = 1, cam.views do
        P.inside(n, f)
    end
end
-- Breite des schmalsten Bildes: So lang darf eine Zeile sein, die in allen steht
function P.narrowest()
    local w = ui.width
    if cam.views == 1 then return w end
    for _, v in P.all() do
        w = math.min(w, v.w)
    end
    return w
end

return P
