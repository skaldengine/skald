-- Der Gang, den beide Szenen haben: wo die Naht liegt, wie weit sie auseinanderstehen und welche Luft dort herrscht.
-- env springt beim Wechsel sofort um. Deshalb blendet jede Seite bis zur Naht auf dieselben Werte.
local M = {
    VERSATZ = v3(30, 4, 10), -- was in der Wiese bei p steht, steht in der Höhle bei p + VERSATZ. Vielfache von 0,25
    NAHT = -17, -- z in der Wiese, in der mittleren Biegung
    LUFT = {
        sun_strength = 0.4,
        sky = 0.5,
        indoor = 1,
        fog = 0.005,
        fog_height = 20,
        exposure = 1.5,
        contrast = 1.1,
        vignette = 0.32,
        wind = 0.3,
        clouds = 0.35,
        sun_color = { 0.8, 0.72, 0.7 },
        zenith = { 0.03, 0.06, 0.15 },
        horizon = { 0.16, 0.18, 0.24 },
    },
}
local frei = {}
for n in M.LUFT do
    frei[n] = world.env[n]
end

local function mische(a, b, k)
    if type(a) == "number" then return a + (b - a) * k end
    local r = {}
    for i = 1, 3 do
        r[i] = a[i] + (b[i] - a[i]) * k
    end
    return r
end

-- k = 0: die Werte der eigenen Szenendatei, 1: die der Naht
function M.luft(k)
    for n, v in M.LUFT do
        world.env[n] = mische(frei[n], v, k)
    end
end
-- Von a nach b wird aus 0 weich 1
function M.stufe(x, a, b) return smooth(clamp((x - a) / (b - a), 0, 1)) end

return M
