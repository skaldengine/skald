-- Reittiere: wie die Kamera ihnen folgt und wie ihre Hufe klingen. Gehört zu skald/mount.
local L = {}

-- Kamera von skald/camera: im Galopp weiter weg und weiter offen, ohne Blick zur Seite kommt sie wieder dahinter
function L.look(h, C, dt)
    local s, o, e = h.s, h.o, h.e
    local r = e.rider
    h.view = h.view or { of = C, dist = C.dist, height = C.height, fov = C.fov, still = 0 }
    local v = h.view
    if not r then
        C.dist, C.fov = damp(C.dist, v.dist, 3, dt), damp(C.fov, v.fov, 3, dt)
        if math.abs(C.fov - v.fov) < 0.1 then
            C.dist, C.fov, h.view = v.dist, v.fov, nil
        end
        return
    end
    local flies = s.sky or h.free
    local k = clamp(s.speed / (if flies then o.dash else o.gallop), 0, 1)
    local far = 5 + e.radius * (if h.free then 6 else 1) + (if flies then 3 else 0)
    C.dist = damp(C.dist, far + 1.6 * k, 2, dt)
    C.fov = damp(C.fov, v.fov + 10 * k, 2, dt)
    v.still = if math.abs(input.look_x) + math.abs(input.look_y) > 0.01 then 0 else v.still + dt
    if v.still > 1.4 and s.speed > o.walk then
        local yaw = if h.free then s.yaw else e.yaw
        C.yaw += wrap(yaw - C.yaw) * (1 - math.exp(-0.9 * k * dt))
    end
end

-- Hufschlag nach dem Boden darunter: `hoof` nennt einen Schläger aus sound.toml oder zwei Klänge { soft, hard }
function L.hoof(h, ev)
    local hoof = h.o.hoof
    if not hoof then return end
    local vol = 0.2 + 0.55 * math.min(ev.force, 1)
    if type(hoof) == "string" then
        audio:hit(hoof, ev.on or ev.pos, vol, { pos = ev.pos })
    else
        audio:play(if ev.on then hoof.hard or hoof.soft else hoof.soft, {
            pos = ev.pos,
            vol = vol,
            pitch = rand(0.92, 1.08),
        })
    end
end

return L
