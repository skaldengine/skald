-- Der Ort antwortet: Feuerschalen, Jadefeuer, pulsende Kristalle, Steinschlag aus der Öffnung.
-- local ort = require("hoehle_licht")
--   ort.start()                 Grundwerte merken, einmal nach dem Laden der Szene
--   ort.dunkel()                alle Feuer aus, nur Lampen und Tageslicht
--   ort.entzuenden(pause, f)    feuer1 … feuer8 paarweise vom Tor zum Thron, dann die Thronfeuer. f(nr, e) je Schale. Wartet.
--   ort.jade(sekunden)          alle Feuer werden jadegrün, die warmen Lampen ersterben, die Kristalle übernehmen. Wartet.
--   ort.warm(sekunden)          zurück
--   ort.puls(staerke, takt)     Kristalle schlagen wie ein Herz: 0 = still, 1 = kräftig
--   ort.steinschlag(n, ziel)    n Brocken brechen aus dem Rand der Öffnung, ziel = Punkt oder nil. aufprall(pos, groesse) je Treffer
--   ort.update(dt)              jeden Tick
local M = { jade_k = 0, puls_k = 0, takt = 0.55, aufprall = nil, brocken = {} }
local JADE = v3(0.25, 1.0, 0.62)
local WEISS = v3(1, 1, 1)
local OEFFNUNG = v3(18, 38, -11.5)      -- Unterkante der Öffnung, wie in art/hoehle_form.py
local grund = {}
local uhr = 0

local function klang(name, d) pcall(function() audio:play(name, d) end) end

function M.start()
    grund = {}
    for _, tag in { "feuerschale", "thronfeuer", "lampenlicht", "kristall", "kristall_klein", "lampen", "jadelicht" } do
        grund[tag] = {}
        for i, e in world:all(tag) do grund[tag][i] = { e = e, power = e.power or 0, fire = e.fire or 0, glow = e.glow or 0, an = 1 } end
    end
    M.jade_k, M.puls_k, M.brocken = 0, 0, {}
end

local function stelle()
    local farbe = lerp(WEISS, JADE, M.jade_k)
    for _, tag in { "feuerschale", "thronfeuer" } do
        for _, g in grund[tag] or {} do
            g.e.fire = g.fire * g.an * (1 + 0.35 * M.jade_k)
            g.e.fire_tint = farbe
            g.e.glow = g.glow * g.an * (1 - 0.85 * M.jade_k)
        end
    end
    for _, tag in { "lampenlicht", "lampen" } do
        for _, g in grund[tag] or {} do
            local k = 1 - 0.8 * M.jade_k
            g.e.power, g.e.glow = g.power * k, g.glow * k
        end
    end
end

function M.dunkel()
    for _, tag in { "feuerschale", "thronfeuer" } do for _, g in grund[tag] do g.an = 0 end end
    stelle()
end

local function zuenden(g)
    local p = g.e.pos + UP * 1.5
    klang("jadefeuer_stoss", { pos = p, vol = 0.8, range = 45 })
    fx:burst({ kind = "glut", pos = p, count = 50, area = { 0.35, 0.1, 0.35 }, vel = UP * 3.5, spread = 1.6, size = 0.02, life = 1.6, gravity = -0.5, drag = 1.2, color = if M.jade_k > 0.5 then { 0.6, 4, 2.2, 1 } else { 5, 2, 0.5, 1 } })
    pcall(function() fx:burst({ kind = "flamme", pos = p, count = 26, area = { 0.4, 0.1, 0.4 }, vel = UP * 3, spread = 0.7, size = 0.6, grow = 0.6, life = 0.7, color = if M.jade_k > 0.5 then { 0.5, 3, 1.7, 0.9 } else { 4, 1.7, 0.5, 0.9 } }) end)
    -- schießt hoch und beruhigt sich
    go(function()
        tween(0.18, function(k) g.an = 2.2 * k; stelle() end)
        tween(0.8, function(k) g.an = lerp(2.2, 1, k); stelle() end)
    end)
end

function M.entzuenden(pause, f)
    pause = pause or 0.45
    for i = 1, 8 do
        for _, g in grund.feuerschale do
            if g.e.name == "feuer" .. i then
                zuenden(g)
                if f then f(i, g.e) end
            end
        end
        if i % 2 == 0 then wait(pause) else wait(0.09) end
    end
    for _, g in grund.thronfeuer do zuenden(g) end
    wait(0.9)
end

local function nach_jade(ziel, s)
    local von = M.jade_k
    tween(s or 1.6, function(k) M.jade_k = lerp(von, ziel, k); stelle() end)
end
function M.jade(s)
    for _, tag in { "feuerschale", "thronfeuer" } do
        for _, g in grund[tag] do pcall(function() fx:burst({ kind = "flamme", pos = g.e.pos + UP * 1.5, count = 20, area = { 0.4, 0.1, 0.4 }, vel = UP * 4, spread = 0.8, size = 0.7, grow = 0.6, life = 0.8, color = { 0.5, 3, 1.7, 0.9 } }) end) end
    end
    nach_jade(1, s)
end
function M.warm(s) nach_jade(0, s) end

function M.puls(staerke, takt) M.puls_k, M.takt = staerke or 1, takt or M.takt end

function M.steinschlag(n, ziel)
    local arten = { "rock_moss_set_01_rock02", "rock_moss_set_01_rock04", "boulder_01", "hoehle_truemmer1" }
    klang("drache_knurren", { vol = 0.25, pitch = 0.45 })
    cam:shake(0.35)
    for i = 1, n or 6 do
        local a, r = rand(0, 6.28), rand(3.5, 7)
        local von = OEFFNUNG + v3(math.cos(a) * r, rand(-1, 3), math.sin(a) * r)
        local auf = if ziel and i == 1 then ziel else v3(rand(-13, 13), 0, rand(-13, 13))
        local g = rand(0.6, 1.35)
        local e = world:spawn({ model = arten[math.floor(rand(1, #arten + 0.999))], pos = von, rot = { rand(0, 360), rand(0, 360), 0 }, scale = g * 0.8, mass = 400 * g, collider = { shape = "sphere", size = { 0.55 * g } }, tags = { "steinschlag" } })
        local t = math.sqrt(2 * (von.y - 0.5) / 9.81)
        e:push((flat(auf) - flat(von)) / t, v3(rand(-3, 3), rand(-3, 3), rand(-3, 3)))
        table.insert(M.brocken, { e = e, g = g, alt = 0, unten = false })
        for _ = 1, 2 do fx:burst({ kind = "staub", pos = von, count = 10, area = { 0.8, 0.4, 0.8 }, vel = -UP * 3, spread = 1, size = 0.7, grow = 3, life = 3, drag = 1, color = { 0.4, 0.42, 0.45, 0.35 } }) end
        wait(rand(0.05, 0.35))
    end
end

function M.update(dt)
    uhr += dt * M.takt
    -- Zwei Schläge kurz hintereinander, dann Ruhe
    local p = uhr % 1
    local schlag = math.exp(-((p - 0.12) / 0.055) ^ 2) + 0.7 * math.exp(-((p - 0.34) / 0.07) ^ 2)
    for _, tag in { "kristall", "kristall_klein", "jadelicht" } do
        for i, g in grund[tag] or {} do
            local ruhig = 1 + 0.08 * math.sin(time.now * 0.9 + i * 1.7)
            local k = ruhig * (1 + 1.2 * M.jade_k) * (1 + M.puls_k * (2.2 * schlag - 0.35))
            g.e.glow, g.e.power = g.glow * k, g.power * k
        end
    end
    for i = #M.brocken, 1, -1 do
        local b = M.brocken[i]
        b.alt += dt
        local q = b.e.pos
        if not b.unten and q.y < 0.9 * b.g + 0.15 then
            b.unten = true
            cam:shake(0.3 * b.g)
            klang("stein_faellt", { pos = q, vol = 0.7, pitch = 0.8, range = 60 })
            fx:burst({ kind = "staub", pos = flat(q) + UP * 0.2, count = 26, area = { 0.6, 0.1, 0.6 }, vel = UP * 1.2, spread = 2.6, size = 0.5, grow = 3.5, life = 1.8, drag = 2.2, color = { 0.20, 0.20, 0.21, 0.34 } })
            fx:burst({ kind = "brocken", pos = flat(q) + UP * 0.3, count = 22, vel = UP * 3.5, spread = 3.2, size = 0.06, life = 1.5, gravity = 9.8, drag = 0.2, color = { 0.28, 0.29, 0.31, 1 } })
            if M.aufprall then M.aufprall(q, b.g) end
        end
        if b.alt > 7 then b.e.dissolve = math.min((b.alt - 7) / 1.2, 1) end
        if b.alt > 8.3 then b.e:remove(); table.remove(M.brocken, i) end
    end
end
return M
