local M = {
    OFFSET = v3(30, 4, 10),
    SEAM = -17,
    AIR = {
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
local free = {}
for n in M.AIR do
    free[n] = world.env[n]
end

local function mix(a, b, k)
    if type(a) == "number" then return a + (b - a) * k end
    local r = {}
    for i = 1, 3 do
        r[i] = a[i] + (b[i] - a[i]) * k
    end
    return r
end

function M.air(k)
    for n, v in M.AIR do
        world.env[n] = mix(free[n], v, k)
    end
end
function M.stage(x, a, b) return smooth(clamp((x - a) / (b - a), 0, 1)) end

return M
