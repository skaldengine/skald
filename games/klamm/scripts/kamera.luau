-- Kamera für den Kampf gegen einen Riesen: zeigt Held und Gegner zusammen, zieht bei Sprüngen und beim Drachen zurück,
-- schneidet nie durch Wände.
--   kamera.folge(held, ziel, dt)   ziel = Kämpfer oder nil      kamera.weite = zusätzliche Meter, kamera.oben =
--     zusätzlicher Blick nach oben
--   kamera.moment(dauer, f)        gelenkter Augenblick: f(t, k) gibt Ort, Blickpunkt, Öffnung, Rolle. In go()
--     benutzen, danach weich zurück
local K = {
    yaw = 0,
    pitch = 8,
    abstand = 4.9,
    hoehe = 1.5,
    seite = 0.42,
    -- Nah am Riesen so viele Grad schräg, damit der Held neben ihm steht und nicht vor seiner Robe untergeht
    schraeg = 26,
    fov = 54,
    weite = 0,
    oben = 0,
    grenze = 19.2,
    mitte = v3(0, 0, 0),
    empf = 1,
    -- Im Gang: innen(p) hält sie zwischen den Wänden, da muss sie vor Ecken nicht springen
    innen = nil,
}

local mag, norm = vector.magnitude, vector.normalize
local von, gelenkt = nil, 0

function K.uebernehmen(s)
    von = { pos = cam.pos, target = cam.target, fov = cam.fov, roll = cam.roll, t = 0, s = s or 0.8 }
end

function K.gelenkt() return gelenkt > 0 end

-- In der Arena bleiben und nicht unter den Boden
local function halte(p)
    local d = flat(p - K.mitte)
    local l = mag(d)
    if l > K.grenze then
        d = d * (K.grenze / l)
        p = v3(K.mitte.x + d.x, p.y, K.mitte.z + d.z)
    end
    local b = world:ground(p.x, p.z) + 0.28
    return if p.y < b then v3(p.x, b, p.z) else p
end

K.halte = halte

function K.folge(h, ziel, dt)
    if gelenkt > 0 then return end
    local e = h.e
    dt = math.max(dt, 1e-4)
    local echt = math.max(time.real_dt, 1e-4)
    K.yaw -= input.look_x * K.empf
    K.pitch = clamp(K.pitch + input.look_y * K.empf, -28, 60)
    local kopf = e.pos + UP * K.hoehe
    local ab, fov, blick = K.abstand, K.fov, nil
    if ziel then
        local z = ziel.e
        local d = dist(e.pos, z.pos)
        local gross = z.scale
        -- Weiche Erfassung: der Gegner darf aus der Mitte wandern, steht er dicht am Helden, dreht die Kamera ruhiger
        local nah = clamp((6.5 - d) / 4.5, 0, 1)
        local neben = wrap(K.yaw - yaw_to(e.pos, z.pos))
        if math.abs(neben) > 9 or not K.flanke then K.flanke = if neben < 0 then -1 else 1 end
        local soll = K.flanke * K.schraeg * smooth(nah) - neben
        local rate = 5.5 * clamp((d - 0.6) / 3, 0.12, 1)
        K.yaw += soll * (1 - math.exp(-rate * echt))
        -- Nah am Riesen weiter weg und tiefer, damit sein Kopf im Bild bleibt
        ab += (gross - 1) * (0.55 + 0.95 * nah)
        fov += 5 * nah
        K.pitch = damp(K.pitch, lerp(9, 3.5, nah) - K.oben, 3, echt)
        -- Höhe des Gegners über dem Boden zieht den Blick mit
        K.zh = damp(K.zh or 0, clamp(z.pos.y, 0, 9), 5, echt)
        ab += K.zh * 0.55
        blick = z.pos * v3(1, 0, 1) + UP * (1.08 * gross + K.zh * 0.6)
    else
        K.zh = 0
    end
    K.weite_ist = damp(K.weite_ist or 0, K.weite, 1.8, echt)
    ab += K.weite_ist
    if h.rennt then
        fov += 4
    end
    K.ab = damp(K.ab or ab, ab, 3.2, echt)
    K.fov_ist = damp(K.fov_ist or fov, fov, 4, echt)
    local r = math.rad(K.pitch)
    local zurueck = dir_of(K.yaw) * -math.cos(r) + UP * math.sin(r)
    local rechts = norm(vector.cross(UP, zurueck))
    local fokus = kopf + rechts * K.seite
    if blick then
        fokus += (blick - fokus) * (0.15 / math.max(1, mag(blick - fokus) / 9))
    end
    -- Held seitlich straff, in der Höhe ruhig verfolgen
    if not K.glatt or mag(K.glatt - fokus) > 7 then K.glatt = fokus end
    local g, a, b = K.glatt, 1 - math.exp(-11 * dt), 1 - math.exp(-5 * dt)
    K.glatt = v3(lerp(g.x, fokus.x, a), lerp(g.y, fokus.y, b), lerp(g.z, fokus.z, a))
    local frei = K.ab
    for _, o in { v3(), rechts * 0.3, rechts * -0.3 } do
        local t = world:ray(K.glatt + o, zurueck, K.ab + 0.4)
        if t then frei = math.min(frei, math.max(t.dist - 0.4, 1.0)) end
    end
    local war = K.jetzt or frei
    K.jetzt = damp(war, frei, if frei < war then (if K.innen then 9 else 26) else 3, echt)
    if not K.innen then K.jetzt = math.min(frei, K.jetzt) end
    local pos = K.glatt + zurueck * K.jetzt
    pos = halte(if K.innen then K.innen(pos) else pos)
    -- Steht sie noch oben auf der Treppe, die er hinabgeht, sieht sie über die Kante
    local boden = world:ground(pos.x, pos.z)
    local stufe = clamp(boden - e.pos.y, 0, 1.2)
    if stufe > 0.2 and not K.innen then pos = v3(pos.x, math.max(pos.y, boden + 0.28 + stufe), pos.z) end
    local hin = K.glatt - zurueck * 4
    -- Blick zwischen Held und Gegner: nah am Riesen höher
    if blick then
        local q = 0.30
        hin = lerp(hin, blick, q)
    end
    if von then
        von.t += echt
        local q = smooth(von.t / von.s)
        pos = lerp(von.pos, pos, q)
        hin = lerp(von.target, hin, q)
        cam.roll = lerp(von.roll, 0, q)
        cam.fov = lerp(von.fov, K.fov_ist, q)
        if q >= 1 then von = nil end
    else
        cam.fov, cam.roll = K.fov_ist, 0
    end
    cam.pos, cam.target = pos, hin
    cam.focus = mag(kopf - pos)
    cam.aperture = 0
    cam.see_through = if K.innen then 0 else 0.9
end

function K.moment(dauer, f, o)
    o = o or {}
    gelenkt += 1
    if o.schnitt then cam:cut() end
    cam.see_through = 0
    local t, a0, z0, f0 = 0, cam.pos, cam.target, cam.fov
    while t < dauer and not (o.abbruch and o.abbruch()) do
        local p, z, fov, roll = f(t, smooth(t / dauer))
        if o.ein and t < o.ein then
            local k = smooth(t / o.ein)
            p, z, fov = lerp(a0, p, k), lerp(z0, z, k), lerp(f0, fov or 45, k)
        end
        cam.pos, cam.target, cam.fov, cam.roll = halte(p), z, fov or 45, roll or 0
        cam.focus = if o.schaerfe then mag(o.schaerfe() - cam.pos) else mag(z - cam.pos)
        cam.aperture = o.blende or 0
        t += wait_real(0)
    end
    gelenkt -= 1
    cam.aperture = 0
    if gelenkt == 0 then
        if o.schnitt_aus then
            cam:cut()
            K.glatt, K.jetzt = nil, nil
        else
            K.uebernehmen(o.zurueck or 0.7)
        end
        if o.hinter then K.yaw = o.hinter() end
    end
end

-- Ohne Schnitt in s Sekunden von irgendwo zurück hinter den Helden
function K.dahinter(e, yaw, s)
    K.yaw, K.pitch, K.glatt, K.jetzt, K.ab, K.fov_ist = yaw or e.yaw, 7, nil, nil, nil, nil
    K.uebernehmen(s)
end

-- Hinter den Helden setzen, zum Beispiel nach einem Neustart
function K.hinter(e, yaw)
    K.yaw, K.pitch, K.glatt, K.jetzt, K.ab = yaw or e.yaw, 7, nil, nil, nil
    cam:cut()
end

return K
