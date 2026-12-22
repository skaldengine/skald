-- Alle Wirkungen des Kampfes an einer Stelle: Funken, Staub, Jadefeuer, Blitz, Spuren, Ringe, Risse, Licht, Beben, Zeit, Klang.
local W = { jade = { 0.5, 3.0, 1.7, 0.9 }, laut = 1, wackeln = 0, blitzweiss = 0, rot = 0, kante = 0, zahl = 0 }
local mag, norm = vector.magnitude, vector.normalize
local JADE = { 1.2, 6.5, 3.8, 1 }
W.GOLD = { 6, 4.2, 1.9, 1 }

-- ---------------------------------------------------------------- Klang. Fehlt eine Aufnahme, bleibt es still
function W.klang(name, p, o)
    o = o or {}
    audio:play(name, { pos = p, vol = (o.vol or 1) * W.laut, pitch = (o.pitch or 1) * rand(0.95, 1.05), range = o.range or 45 })
end
-- ---------------------------------------------------------------- Beben und Zeit
-- Beben mit Entfernung: starke Schläge weit weg sind nur zu spüren
function W.beben(k, p)
    if p then k *= clamp(1.25 - mag(p - cam.pos) / 34, 0.15, 1) end
    cam:shake(k)
end
function W.halt(s) time:hitstop(s) end
local lauf = nil
-- Zeitlupe in echten Sekunden, weich hinein und hinaus
function W.zeitlupe(k, dauer, aus)
    if lauf then stop(lauf) end
    lauf = go(function()
        time.scale = k; wait_real(dauer)
        tween_real(aus or 0.35, function(q) time.scale = lerp(k, 1, q) end)
        time.scale = 1; lauf = nil
    end)
end
function W.zeit_normal() if lauf then stop(lauf); lauf = nil end; time.scale = 1 end
-- ---------------------------------------------------------------- Licht: acht Lampen im Wechsel
local lampen, naechste = {}, 1
function W.licht(p, farbe, kraft, dauer, reich)
    local i = naechste; naechste = naechste % 8 + 1
    if lampen[i] and lampen[i].e.alive then lampen[i].e:remove() end
    lampen[i] = { e = world:spawn{ name = "lampe" .. i, pos = p, light = { pos = { 0, 0, 0 }, color = farbe, power = kraft, range = reich or 16, radius = 0.25 } }, k = kraft, t = 0, d = dauer }
    return lampen[i]
end
-- Führungslicht: hebt Held und Orun aus dem Dunkel, ohne die Höhle aufzuhellen. Hängt an der Kamera, damit die Kante immer steht
W.FUEHRUNG = { orun = { farbe = { 0.88, 0.95, 1.0 }, kraft = 62, reich = 11, weich = 1.6 }, kante = { farbe = { 0.62, 0.90, 1.0 }, kraft = 34, reich = 9, weich = 2.2 }, held = { farbe = { 1.0, 0.86, 0.66 }, kraft = 8, reich = 5, weich = 0.8 } }
local fl = {}
local function lampe(k, p, an)
    local w = W.FUEHRUNG[k]
    if not fl[k] or not fl[k].alive then fl[k] = world:spawn{ name = "fuehrung_" .. k, pos = p, light = { pos = { 0, 0, 0 }, color = w.farbe, power = 0, range = w.reich, radius = w.weich } } end
    fl[k].pos = p; fl[k].power = w.kraft * an
end
function W.fuehrung(h, o, an)
    local c = norm(flat(cam.pos - o.pos) + v3(0, 0, 1e-3)); local q = v3(-c.z, 0, c.x); local g = o.scale
    lampe("orun", o.pos + c * (1.7 * g) + q * (1.3 * g) + UP * (2.5 * g), if o.visible then an else 0)
    lampe("kante", o.pos - c * (1.4 * g) - q * (0.7 * g) + UP * (2.9 * g), if o.visible then an else 0)
    local d = norm(flat(cam.pos - h.pos) + v3(0, 0, 1e-3)); lampe("held", h.pos - d * 0.9 + v3(-d.z, 0, d.x) * 1.3 + UP * 2.7, an)
end
-- ---------------------------------------------------------------- Bodenzeichen: Risse glühen nach und vergehen
local zeichen = {}
function W.zeichen(modell, p, yaw, groesse, dauer, o)
    o = o or {}
    if #zeichen > 46 then local z = table.remove(zeichen, 1); if z.e.alive then z.e:remove() end end
    local e = world:spawn{ model = modell, pos = v3(p.x, world:ground(p.x, p.z) + 0.012 + (W.zahl % 7) * 0.0016, p.z), rot = { yaw, 0, 0 }, scale = groesse, glow = o.glut or 3, rt = false, snow = 0, paint = o.farbe and { glutriss = o.farbe } or nil }
    W.zahl += 1
    table.insert(zeichen, { e = e, t = 0, d = dauer, glut = o.glut or 3, wachs = o.wachs or 0.12, gr = groesse, halt = o.halt, puls = o.puls })
    return zeichen[#zeichen]
end
-- ---------------------------------------------------------------- Teilchen
function W.funken(p, r, n, farbe)
    fx:burst{ kind = "funke", pos = p, count = n or 30, vel = r * 5 + UP * 2, spread = 5, size = 0.012, life = 0.42, gravity = 13, drag = 1.2, color = farbe or { 6, 3.4, 1.3, 1 } }
end
function W.staub(p, n, gr, k)
    fx:burst{ kind = "staub", pos = p + UP * 0.12, count = n, area = v3(0.3, 0.05, 0.3), vel = UP * 0.7, spread = k or 1.6, size = gr or 0.22, grow = 5, life = 1.5, drag = 2.6, color = { 0.26, 0.265, 0.255, 0.13 } }
end
function W.steine(p, n, k)
    fx:burst{ kind = "brocken", pos = p + UP * 0.1, count = n, area = v3(0.3, 0.05, 0.3), vel = UP * (k or 5), spread = (k or 5) * 0.75, size = 0.035, life = 1.5, gravity = 17, drag = 0.25, color = { 0.20, 0.20, 0.19, 1 } }
end
function W.flamme(p, n, gr, area, hoch)
    fx:burst{ kind = "flamme", pos = p, count = n, area = area or v3(0.2, 0.05, 0.2), vel = UP * (hoch or 1.6), spread = 0.6, size = gr or 0.42, grow = 0.7, life = 0.75, drag = 0.8, color = W.jade }
end
function W.glut(p, n, k) fx:burst{ kind = "glut", pos = p, count = n, area = v3(0.5, 0.3, 0.5), vel = UP * 1.4, spread = k or 2.2, size = 0.013, life = 1.9, gravity = -0.5, drag = 1.6, wind = 0.4, color = { 1.4, 7, 4, 1 } } end
function W.rauch(p, n)
    fx:burst{ kind = "staub", pos = p, count = n, area = v3(0.7, 1.6, 0.7), vel = UP * 0.8, spread = 2.4, size = 0.55, grow = 3.4, life = 1.3, drag = 2.2, color = { 0.10, 0.34, 0.24, 0.24 } }
    local b = v3(p.x, world:ground(p.x, p.z) + 0.25, p.z)
    -- Die Flammen schießen vom Boden hoch, in der Luft hängende sähen aus wie Tropfen
    fx:burst{ kind = "flamme", pos = b, count = n, area = v3(0.55, 0.15, 0.55), vel = UP * 4.4, spread = 0.9, size = 0.85, grow = 0.5, life = 0.5, drag = 1.4, color = W.jade }
    W.glut(p, math.floor(n * 0.6), 3)
end
-- ---------------------------------------------------------------- Große Zeichen
function W.ring(p, von, bis, dauer, farbe, breite) fx:ring{ pos = p, from = von, to = bis, life = dauer, width = breite or 0.8, color = farbe or JADE } end
-- Radius des Rings zu einem Zeitpunkt, gleiche Kurve wie im Programm
function W.ring_radius(von, bis, q) return von + (bis - von) * (1 - (1 - clamp(q, 0, 1)) ^ 1.7) end
function W.warnkreis(p, r, dauer, farbe) fx:ring{ pos = p, from = r, to = r, life = dauer, width = r, color = farbe or { 0.9, 4.2, 2.6, 0.55 } } end
function W.blitz(p, stark)
    stark = stark or 1
    local oben = p + v3(rand(-3, 3), 26, rand(-3, 3))
    fx:bolt{ from = oben, to = p, color = { 8, 16, 13, 1 }, width = 0.11 * stark, life = 0.34, jag = 1.0 }
    fx:bolt{ from = oben + v3(1, -4, 0.5), to = p + v3(rand(-0.4, 0.4), 0, rand(-0.4, 0.4)), color = { 3, 9, 7, 1 }, width = 0.05, life = 0.22, jag = 1.3 }
    W.licht(p + UP * 1.4, { 0.55, 1, 0.88 }, 190 * stark, 0.28, 24)
    W.zeichen("riss", p, rand(0, 360), 1.35 * stark, 3.2, { glut = 2.2 })
    W.funken(p + UP * 0.1, UP, 34, { 4, 9, 7, 1 }); W.steine(p, 14, 6); W.staub(p, 10, 0.3, 2.4)
    W.klang("blitz", p, { range = 90 }); W.beben(0.55 * stark, p)
end
-- Kurze Blitze über eine Strecke, für Klinge und Klaue
function W.knistern(a, b, k) fx:bolt{ from = a, to = b, color = { 1.0, 3.0, 2.4, 1 }, width = 0.02 * (k or 1), life = 0.12, jag = 0.35 } end
-- Einschlag einer schweren Waffe
function W.einschlag(p, stark, feuer)
    W.zeichen("riss", p, rand(0, 360), 1.5 * stark, 5, { glut = if feuer then 2.6 else 0.0 })
    W.steine(p, math.floor(26 * stark), 5.5 + stark); W.staub(p, math.floor(22 * stark), 0.34, 3.2)
    W.funken(p + UP * 0.1, UP, math.floor(26 * stark), if feuer then { 2, 8, 5, 1 } else nil)
    if feuer then W.flamme(p, math.floor(16 * stark), 0.5, v3(0.6, 0.05, 0.6), 2.6); W.glut(p, 18, 3); W.licht(p + UP * 0.8, { 0.3, 1, 0.65 }, 150 * stark, 0.5, 18) end
    fx:burst{ kind = "gischt", pos = p + UP * 0.1, count = math.floor(16 * stark), area = v3(0.8, 0, 0.8), vel = UP * 3.2, spread = 2.6, size = 0.10, grow = 1.8, life = 0.7, gravity = 11, color = { 0.7, 0.78, 0.8, 0.30 } }
    W.beben(0.85 * stark, p)
end
-- ---------------------------------------------------------------- Treffer
function W.treffer(p, r, stark, wer)
    -- Orun ist Rüstung und altes Holz: Funken und Splitter, dazu ein Hauch Jade
    W.funken(p, r, if stark then 46 else 22)
    fx:burst{ kind = "brocken", pos = p, count = if stark then 16 else 7, vel = r * 3 + UP * 2, spread = 3.2, size = 0.02, life = 0.8, gravity = 14, color = { 0.32, 0.27, 0.18, 1 } }
    fx:burst{ kind = "glut", pos = p, count = if stark then 14 else 6, vel = r * 2 + UP, spread = 2.5, size = 0.012, life = 0.7, color = { 1.4, 6, 3.6, 1 } }
    W.licht(p + r * 0.4, { 1, 0.75, 0.45 }, if stark then 70 else 26, 0.13, 8)
end
function W.verletzt(p, r, stark)
    fx:burst{ kind = "brocken", pos = p, count = if stark then 26 else 14, vel = r * 3 + UP * 1.5, spread = 2.2, size = 0.014, life = 0.7, gravity = 13, color = { 0.24, 0.012, 0.01, 1 } }
    fx:burst{ kind = "staub", pos = p, count = 5, vel = r * 1.5, spread = 0.9, size = 0.10, grow = 3, life = 0.45, color = { 0.22, 0.02, 0.015, 0.35 } }
    W.rot = math.max(W.rot, if stark then 1 else 0.65)
end
function W.abgewehrt(p, r, perfekt)
    W.funken(p, r, if perfekt then 90 else 34, if perfekt then { 9, 7, 4, 1 } else nil)
    W.licht(p, if perfekt then { 1, 0.86, 0.6 } else { 1, 0.7, 0.4 }, if perfekt then 85 else 40, if perfekt then 0.22 else 0.12, if perfekt then 11 else 8)
    if perfekt then W.ring(v3(p.x, world:ground(p.x, p.z), p.z), 0.3, 3.4, 0.34, { 3.6, 2.7, 1.5, 0.8 }, 0.35); W.kante = 0.7 end
end
-- ---------------------------------------------------------------- Spuren an der Klinge
local spuren = {}
function W.spur(e, farbe, leben, ab)
    W.spur_aus(e)
    spuren[e.id] = fx:trail{ who = e, color = farbe, life = leben or 0.2, from = ab or 0.35 }
end
function W.spur_aus(e) if spuren[e.id] then fx:stop(spuren[e.id]); spuren[e.id] = nil end end

-- ---------------------------------------------------------------- Jeden Schritt
function W.update(dt)
    for i, l in lampen do
        if not l.e.alive then lampen[i] = nil; continue end
        l.t += dt; local q = l.t / l.d
        if q >= 1 then l.e:remove(); lampen[i] = nil else l.e.power = l.k * (1 - q) ^ 1.8 end
    end
    for i = #zeichen, 1, -1 do
        local z = zeichen[i]; z.t += dt
        if not z.e.alive then table.remove(zeichen, i); continue end
        local q = clamp(z.t / z.wachs, 0, 1); z.e.scale = z.gr * (0.35 + 0.65 * (1 - (1 - q) ^ 3))
        if z.halt then z.e.glow = z.glut * (0.75 + 0.25 * math.sin(z.t * 5)) * q; continue end
        local r = z.t / z.d
        z.e.glow = z.glut * math.max(0, 1 - r * 1.35) ^ 1.6 * (0.85 + 0.15 * math.sin(z.t * 23))
        if r > 0.7 then z.e.dissolve = (r - 0.7) / 0.3 end
        if r >= 1 then z.e:remove(); table.remove(zeichen, i) end
    end
    local r = time.real_dt
    W.rot = math.max(0, W.rot - r * 1.9); W.blitzweiss = math.max(0, W.blitzweiss - r * 3.2); W.kante = math.max(0, W.kante - r * 1.8)
end
-- Rückmeldung am Bildrand: rot bei Treffern, Gold bei Parade, weiß bei der Wende
function W.draw(leben)
    local b = ui.width
    local k = math.max(W.rot * 0.55, (1 - clamp(leben / 0.3, 0, 1)) * (0.28 + 0.10 * math.sin(time.now * 5)))
    local rand_ = function(f, a)
        if a < 0.01 then return end
        local v, n = { f[1], f[2], f[3], a }, { f[1], f[2], f[3], 0 }
        ui:gradient(0, 0, b, 210, v, n, true); ui:gradient(0, 870, b, 210, n, v, true)
        ui:gradient(0, 0, 300, 1080, v, n, false); ui:gradient(b - 300, 0, 300, 1080, n, v, false)
    end
    rand_({ 0.34, 0.01, 0.01 }, k); rand_({ 0.9, 0.7, 0.35 }, W.kante * 0.22)
    if W.blitzweiss > 0.01 then ui:rect(0, 0, b, 1080, { 0.8, 1, 0.93, W.blitzweiss * 0.75 }) end
end
return W
