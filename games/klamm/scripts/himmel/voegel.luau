-- Himmel, einzelner Vogel: Stellungen, Flügelschlag und Lage im Flug.
local floor, atan2 = math.floor, math.atan2
local grad = 180 / math.pi
local V = {}

local POSE = { vogel = { "vogel0", "vogel1", "vogel2", "vogel3" }, segler = { "segler0", "segler1", "segler2" } }
-- Reihenfolge der Stellungen in einem Flügelschlag, dahinter die zum Gleiten
local SCHLAG = { vogel = { 1, 2, 3, 4, 4, 3, 2 }, segler = { 1, 2, 3, 2 } }
local GLEIT = { vogel = 3, segler = 2 }

function V.neu(art, p, v, farbe, groesse)
    local b = {
        art = art,
        p = p,
        v = v,
        i = 1,
        ph = rand(0, 1),
        takt = if art == "segler" then rand(8, 10) else rand(3.6, 4.8),
        gl = rand(0.4, 2),
        schl = true,
        g = groesse,
    }
    local t = rand(0.75, 1.25)
    -- Ein Ding für alle Stellungen: Es weiß, wo es im letzten Bild war. Eines je Stellung stünde beim Umschalten noch
    -- dort, wo es zuletzt zu sehen war, und der Vogel flimmerte
    b.e = world:spawn {
        model = POSE[art][1],
        pos = p,
        scale = groesse,
        rt = false,
        wind = false,
        tint = { farbe[1] * t, farbe[2] * t, farbe[3] * t, 1 },
        tags = { "himmel" },
    }
    return b
end

function V.weg(b)
    if b.e.alive then b.e:remove() end
end

-- Alle Vögel einer Liste entfernen
function V.alle_weg(liste)
    for _, b in liste do
        V.weg(b)
    end
end

-- Stellung, Ort und Lage setzen. a = Beschleunigung, eile = wie sehr er schlägt
function V.zeige(b, dt, a, eile)
    local S = SCHLAG[b.art]
    b.gl -= dt
    if b.gl <= 0 then
        b.schl = not b.schl
        b.gl = if b.schl then rand(0.7, 2.2) elseif b.art == "segler" then rand(0.6, 2.4) else rand(0.35, 1.3)
    end
    local i
    if b.schl or eile > 0.35 or b.v.y > 2.4 then
        b.ph += dt * b.takt * (1 + 0.5 * eile)
        i = S[floor(b.ph * #S) % #S + 1]
    else
        i = GLEIT[b.art]
    end
    if i ~= b.i then
        b.i = i
        b.e.model = POSE[b.art][i]
    end
    local e, v = b.e, b.v
    e.pos = b.p
    local h = math.sqrt(v.x * v.x + v.z * v.z) + 1e-3
    local quer = (a.x * v.z - a.z * v.x) / h
    b.r = damp(b.r or 0, clamp(quer * 5, -68, 68), 5, dt)
    e:rotate(atan2(-v.x, -v.z) * grad, atan2(v.y, h) * grad * 0.8, b.r)
end

return V
