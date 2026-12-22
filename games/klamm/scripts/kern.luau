-- Kern des Kampfes: Leben, Haltung, Klingentreffer, Flächentreffer, Zahlen für die Auswertung.
-- Wer getroffen wird, entscheidet selbst, was passiert: f.abwehr(act, von, ort, richtung) gibt "durch", "daneben",
-- "block" oder "parade".
-- Zeichen in den Clips: an (Wert = Glied), aus, weg, frei, drehen_aus … Alle gehen zusätzlich als
-- emit("zeichen:<name>") hinaus.
local M = { liste = {}, zahlen = {}, uhr = 0, mitte = v3(0, 0, 0), radius = 16.6 }
local F = {}
F.__index = F

function M.neu(e, o)
    local f = setmetatable({
        e = e,
        leben = o.leben,
        max = o.leben,
        haltung = o.haltung or 100,
        max_haltung = o.haltung or 100,
        team = o.team,
        unverwundbar = 0,
        gezeigt = o.leben,
        schlaege = {},
        zustand = "frei",
        t = 0,
        faktor = 1,
        verwundbar = 1,
        seit_treffer = 99,
    }, F)
    table.insert(M.liste, f)
    return f
end

function M.von(e)
    for _, f in M.liste do
        if f.e == e then return f end
    end
    return nil
end

function F:tot() return self.leben <= 0 end
function F:heilen(n) self.leben = math.min(self.max, self.leben + n) end
-- Höhe über dem, was sie trägt: Gelände, Fels oder Steg. Steht sie darauf, ist sie 0
function F:hoehe()
    local p = self.e.pos
    return p.y - world:ground(p.x, p.z, p.y + 0.1)
end

-- Klinge oder Knochen scharf schalten
function F:scharf(act)
    if act.schaden == nil then return end
    self.schlaege[self.e:attack({ radius = act.radius, bone = act.knochen })] = act
    M.merke(act.name, "schlag")
end

function F:stumpf() self.e:attack_end() end

function F:update(dt)
    self.t += dt
    self.seit_treffer += dt
    self.unverwundbar = math.max(0, self.unverwundbar - dt)
    -- Der helle Rest im Balken läuft nach einer kurzen Pause nach
    if self.gezeigt > self.leben then
        if self.seit_treffer > 0.7 then self.gezeigt = math.max(self.leben, self.gezeigt - self.max * 0.45 * dt) end
    else
        self.gezeigt = self.leben
    end
end

-- Dicht am Riesen geht die Klinge über den Kopf hinweg. Deshalb zählt auch der Schaft: überstreicht er den Ort des
-- Ziels tief genug, trifft er.
-- Jeden Schritt rufen, solange der Schlag scharf ist. act.einmal muss gesetzt sein
function M.schaft(f, z, act, hoch)
    if act.hat or z:tot() then return end
    local e, p = f.e, z.e.pos
    local a, s = e:blade()
    local d, ra, rs = dist(e.pos, p), dist(e.pos, a), dist(e.pos, s)
    local w = wrap(yaw_to(e.pos, s) - e.yaw)
    local alt = f.schaft_w or w
    f.schaft_w = w
    if d > rs + 0.2 then return end
    local y = lerp(a.y, s.y, clamp((d - ra) / math.max(rs - ra, 0.2), 0, 1))
    if y - p.y > (hoch or 2.45) or s.y - p.y > 3 then return end
    local u, rand_ = wrap(yaw_to(e.pos, p) - e.yaw), math.deg(math.asin(math.min(0.42 / math.max(d, 0.5), 1)))
    local weg = wrap(w - alt)
    local v = wrap(u - alt)
    if (weg >= 0 and v > -rand_ and v < weg + rand_) or (weg < 0 and v < rand_ and v > weg - rand_) then
        act.hat = true
        M.treffen(
            z,
            f,
            act,
            v3(p.x, p.y + clamp(y - p.y, 0.7, 1.6), p.z),
            dir_of(e.yaw + u + (if weg >= 0 then 65 else -65))
        )
    end
end

-- Zahlen für die Auswertung: wie oft ein Angriff kam und was aus ihm wurde
function M.merke(name, was)
    if not name then return end
    local z = M.zahlen[name]
    if not z then
        z = {}
        M.zahlen[name] = z
    end
    z[was] = (z[was] or 0) + 1
end

-- Einen Treffer zustellen. Gibt zurück, was daraus wurde
function M.treffen(f, von, act, ort, richtung)
    if f:tot() then return "tot" end
    local wie = if f.abwehr then f:abwehr(act, von, ort, richtung) elseif f.unverwundbar > 0 then "daneben" else "durch"
    if von then M.merke(act.name, wie) end
    if wie == "daneben" then
        emit("daneben", { f = f, von = von, act = act, ort = ort })
        return wie
    end
    if wie == "gegriffen" then
        emit("gegriffen", { f = f, von = von, act = act })
        return wie
    end
    if wie == "block" or wie == "parade" then
        emit(wie, { f = f, von = von, act = act, ort = ort, richtung = richtung })
        return wie
    end
    local n = act.schaden * (if von then von.faktor else 1) * f.verwundbar * (act.faktor or 1)
    f.leben = math.max(0, f.leben - n)
    f.seit_treffer = 0
    local h = (act.haltung or 0) * (if von then von.haltungsfaktor or 1 else 1)
    if not f.haltung_fest then f.haltung = math.max(0, f.haltung - h) end
    emit("treffer", { f = f, von = von, act = act, ort = ort, richtung = richtung, menge = n })
    if f.leben <= 0 then
        f:stumpf()
        emit("gefallen", { f = f, von = von, act = act })
    elseif f.haltung <= 0 and not f.haltung_fest then
        emit("haltung_bricht", { f = f, von = von, act = act })
    end
    return wie
end

-- Fläche: alle Gegner im Umkreis. o = { ort, radius, act, hoehe = bis zu dieser Fußhöhe (0,5), richtung, winkel }
function M.flaeche(von, o)
    local hat = nil
    for _, f in M.liste do
        if f.team == von.team or f:tot() then continue end
        local d = flat(f.e.pos - o.ort)
        local l = vector.magnitude(d)
        if l > o.radius + 0.25 or f:hoehe() > (o.hoehe or 0.5) then continue end
        if o.winkel and l > 0.4 and math.abs(wrap(yaw_to(o.ort, f.e.pos) - o.richtung)) > o.winkel then continue end
        hat = M.treffen(f, von, o.act, f.e.pos + UP * 1.0, if l > 0.05 then d / l else v3(0, 0, 1))
    end
    return hat
end

on("hit", function(ev)
    local von, f = M.von(ev.who), M.von(ev.target)
    if not von or not f or von.team == f.team then return end
    local act = von.schlaege[ev.key]
    if act and not (act.einmal and act.hat) then
        act.hat = true
        M.treffen(f, von, act, ev.pos, ev.dir)
    end
end)

on("anim", function(ev)
    local f = M.von(ev.who)
    if f then
        if ev.name == "aus" then f:stumpf() end
        if f.zeichen then f:zeichen(ev.name, ev.value) end
    end
    emit("zeichen:" .. ev.name, { wer = ev.who, f = f, wert = ev.value })
end)

on("done", function(ev)
    local f = M.von(ev.who)
    if f and f.fertig then f:fertig(ev.clip) end
end)

-- Gefahren am Boden, für Prüfspieler: trifft(p, v) sagt, ob es am Ort p in v Sekunden wehtut. weg = Richtung zum
-- Ausweichen oder nil (durchrollen)
M.gefahren = {}
function M.gefahr(dauer, trifft, weg) table.insert(M.gefahren, { bis = M.uhr + dauer, trifft = trifft, weg = weg }) end

-- Niemand verlässt die Arena, auch nicht mit einem Ausfallschritt oder einem Treffer
function M.halten(e, radius)
    local d = flat(e.pos - M.mitte)
    local l = vector.magnitude(d)
    local r = radius or M.radius
    if l > r then
        local p = M.mitte + d * (r / l)
        e.pos = v3(p.x, e.pos.y, p.z)
    end
end

function M.update(dt)
    M.uhr += dt
    for i = #M.gefahren, 1, -1 do
        if M.gefahren[i].bis < M.uhr then table.remove(M.gefahren, i) end
    end
    for _, f in M.liste do
        f:update(dt)
    end
end

return M
