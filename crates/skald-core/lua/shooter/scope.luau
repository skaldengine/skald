-- Bild durch ein Zielfernrohr, gezeichnet über das ganze Bild eines Platzes.
local arms = require("skald/arms")

-- s: Schütze, `wide` mal `high`: Größe des Bilds
return function(s, wide, high)
    if not s or not s.first then return end
    local w = arms.now(s.arms)
    if not w or not w.aim.scope or s.arms.aim < 0.85 then return end
    local k = (s.arms.aim - 0.85) / 0.15
    wide, high = wide or ui.width, high or 1080
    local cx, cy = wide / 2, high / 2
    local r = math.min(cx, cy) * 0.87
    local black = { 0.004, 0.004, 0.005, k }
    ui:rect(0, 0, cx - r, high, black)
    ui:rect(cx + r, 0, cx - r, high, black)
    ui:rect(cx - r, 0, r * 2, cy - r, black)
    ui:rect(cx - r, cy + r, r * 2, cy - r, black)
    -- Dicker Ring deckt die Ecken ab, ein weicher den Rand
    ui:ring(cx, cy, r + 380, 382, 1, black)
    ui:ring(cx, cy, r + 2, 16, 1, { 0, 0, 0, 0.55 * k })
    local ink = { 0.01, 0.01, 0.01, 0.9 * k }
    ui:line(cx - r, cy, cx - 60, cy, 5, ink)
    ui:line(cx + 60, cy, cx + r, cy, 5, ink)
    ui:line(cx, cy + 60, cx, cy + r, 5, ink)
    ui:line(cx - 60, cy, cx + 60, cy, 1.6, ink)
    ui:line(cx, cy - 60, cx, cy + 60, 1.6, ink)
end
