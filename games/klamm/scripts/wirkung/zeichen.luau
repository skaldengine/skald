-- Wirkung, Bodenzeichen: Risse und Runen glühen nach und vergehen.
local W = require("wirkung/stand")
local Z = {}

local zeichen = {}

function W.zeichen(modell, p, yaw, groesse, dauer, o)
    o = o or {}
    if #zeichen > 46 then
        local z = table.remove(zeichen, 1)
        if z.e.alive then z.e:remove() end
    end
    local e = world:spawn {
        model = modell,
        pos = v3(p.x, world:ground(p.x, p.z) + 0.012 + (W.zahl % 7) * 0.0016, p.z),
        rot = { yaw, 0, 0 },
        scale = groesse,
        glow = o.glut or 3,
        rt = false,
        snow = 0,
        paint = o.farbe and { glutriss = o.farbe } or nil,
    }
    W.zahl += 1
    table.insert(zeichen, {
        e = e,
        t = 0,
        d = dauer,
        glut = o.glut or 3,
        wachs = o.wachs or 0.12,
        gr = groesse,
        halt = o.halt,
        puls = o.puls,
    })
    return zeichen[#zeichen]
end

function Z.update(dt)
    for i = #zeichen, 1, -1 do
        local z = zeichen[i]
        z.t += dt
        if not z.e.alive then
            table.remove(zeichen, i)
            continue
        end
        local q = clamp(z.t / z.wachs, 0, 1)
        z.e.scale = z.gr * (0.35 + 0.65 * (1 - (1 - q) ^ 3))
        if z.halt then
            z.e.glow = z.glut * (0.75 + 0.25 * math.sin(z.t * 5)) * q
            continue
        end
        local r = z.t / z.d
        z.e.glow = z.glut * math.max(0, 1 - r * 1.35) ^ 1.6 * (0.85 + 0.15 * math.sin(z.t * 23))
        if r > 0.7 then z.e.dissolve = (r - 0.7) / 0.3 end
        if r >= 1 then
            z.e:remove()
            table.remove(zeichen, i)
        end
    end
end

return Z
