-- Eine weiche Kurve durch Punkte (Catmull-Rom), für Kamerafahrten.
-- kurve(T, x): T = { { x, y, z } … } aus einer Datei in werte/, x = 0 … #T - 1
return function(T, x)
    local n = #T
    local i = math.min(math.floor(x) + 1, n - 1)
    local f = x - i + 1
    local function q(j)
        local p = T[clamp(j, 1, n)]
        return v3(p[1], p[2], p[3])
    end
    local A, B, C, D = q(i - 1), q(i), q(i + 1), q(i + 2)
    return (B * 2 + (C - A) * f + (A * 2 - B * 5 + C * 4 - D) * f * f + (B * 3 - A - C * 3 + D) * f * f * f) * 0.5
end
