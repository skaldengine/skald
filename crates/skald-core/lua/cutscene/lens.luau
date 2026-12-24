-- Spur der Kamera: Was über dem Bild der Einstellung liegt, auch über Schnitte hinweg.
-- Linse, Schärfe, Handkamera, Erschütterung, Versatz
local ease = require("skald/cutscene/ease")
local shots = require("skald/cutscene/shots")
local L = {}

function L.start(tr)
    local ring = nil
    for _, k in tr.key do
        if k.lens then k.fov = shots.lens(k.lens) end
        if k.focus and type(k.focus) ~= "number" then ring = true end
        if type(k.focus) == "string" then k.focus = shots.point(k.focus) end
    end
    local now = 0
    local far = function(v, pos)
        if type(v) == "number" then return v end
        return vector.magnitude((if type(v) == "function" then v() else v3(v[1], v[2], v[3])) - pos)
    end
    local sharp = function(pos)
        local a, b
        for _, k in tr.key do
            if k.focus ~= nil and k.t <= now then a = k elseif k.focus ~= nil then b = b or k end
        end
        if not a then return nil end
        local d = far(a.focus, pos)
        if not b then return d end
        return 1 / lerp(1 / d, 1 / far(b.focus, pos), ease.at(b.ease, (now - a.t) / (b.t - a.t)))
    end
    return {
        step = function(t) now = t end,
        hit = function(k, age)
            if k.shake and not age then cam:shake(k.shake) end
        end,
        over = function(p)
            local v = function(n, before) return ease.value(tr.key, n, now, before) end
            p.fov = v("fov", p.fov) or p.fov
            p.roll += v("roll", 0) or 0
            p.aperture = v("aperture", p.aperture) or p.aperture
            p.sway = v("handheld", p.sway or 0) or p.sway
            local o = v("offset", { 0, 0, 0 })
            if o then
                local ahead = vector.normalize(p.target - p.pos)
                local right = vector.normalize(vector.cross(ahead, UP))
                local by = right * o[1] + UP * o[2] - ahead * o[3]
                p.pos, p.target = p.pos + by, p.target + by
            end
            p.focus = (if ring then sharp(p.pos) else v("focus", p.focus)) or p.focus
            return p
        end,
    }
end

return L
