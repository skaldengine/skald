-- Explosionen: Wände schützen, am Rand bleibt weniger. Wen es trifft, entscheidet der Aufrufer.
local M = {}

-- Anteil eines Körpers, den die Stelle `from` sieht: Kopf, Brust, Knie
function M.open(from, e)
    local seen, s = 0, e.scale
    for _, h in { 1.6, 1.1, 0.45 } do
        local to = e.pos + v3(0, h * s, 0)
        local d = to - from
        local len = vector.magnitude(d)
        if len < 0.5 then return 1 end
        if not world:ray(from, d, len - 0.25) then seen += 1 end
    end
    return seen / 3
end
-- b: { radius, damage, edge, push }, who: Liste von Dingen. hit(e, k, dir, dist) mit k = Anteil 0 bis 1
function M.at(pos, b, who, hit)
    for _, e in who do
        if not e.alive then continue end
        local mid = e.pos + v3(0, 0.9 * e.scale, 0)
        local d = vector.magnitude(mid - pos)
        -- Der Körper ist breit, gemessen wird bis zu seiner Seite
        local near = math.max(d - 0.35, 0)
        if near >= b.radius then continue end
        local k = lerp(1, b.edge or 0, near / b.radius) * M.open(pos + v3(0, 0.12, 0), e)
        if k > 0.01 then
            hit(e, k, if d > 0.05 then (mid - pos) / d else UP, d)
        end
    end
end

return M
