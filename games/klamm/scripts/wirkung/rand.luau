-- Wirkung, Bildrand: rot bei Treffern, Gold bei Parade, weiß bei der Wende.
local W = require("wirkung/stand")
local R = {}

-- leben = 0…1: unter einem Drittel schlägt der Rand rot
function W.draw(leben)
    local b = ui.width
    local k = math.max(W.rot * 0.55, (1 - clamp(leben / 0.3, 0, 1)) * (0.28 + 0.10 * math.sin(time.now * 5)))
    local rahmen = function(f, a)
        if a < 0.01 then return end
        local v, n = { f[1], f[2], f[3], a }, { f[1], f[2], f[3], 0 }
        ui:gradient(0, 0, b, 210, v, n, true)
        ui:gradient(0, 870, b, 210, n, v, true)
        ui:gradient(0, 0, 300, 1080, v, n, false)
        ui:gradient(b - 300, 0, 300, 1080, n, v, false)
    end
    rahmen({ 0.34, 0.01, 0.01 }, k)
    rahmen({ 0.9, 0.7, 0.35 }, W.kante * 0.22)
    if W.blitzweiss > 0.01 then ui:rect(0, 0, b, 1080, { 0.8, 1, 0.93, W.blitzweiss * 0.75 }) end
end

function R.update(r)
    W.rot = math.max(0, W.rot - r * 1.9)
    W.blitzweiss = math.max(0, W.blitzweiss - r * 3.2)
    W.kante = math.max(0, W.kante - r * 1.8)
end

return R
