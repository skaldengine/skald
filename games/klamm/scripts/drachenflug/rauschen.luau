-- Rauschen aus Sinuswellen, je Drache versetzt: rau(d, zeit, versatz), rund -1…1.
local sin = math.sin

local function rau(d, t, k)
    t += d.saat
    return sin(t + k) * 0.5 + sin(t * 2.31 + k * 2.7) * 0.3 + sin(t * 4.7 + k * 1.3) * 0.2
end

return rau
