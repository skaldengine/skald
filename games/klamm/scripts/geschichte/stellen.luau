-- Die Geschichte, Stellen am Weg: herantreten, Taste, dann lesen oder etwas tun.
--   stellen.neu { ort = v3(…), weit = 2.3, wort = "tun.lesen", eintrag = "stein1" }   liest codex/stein1.toml vor
--   stellen.neu { …, tun = function() … end, wenn = function() return … end }          tut etwas, solange es geht
local A = require("anzeige")
local codex = require("skald/codex")
local S = { alle = {} }
local lesen, nah = nil, nil

function S.neu(o)
    o.weit = o.weit or 2.3
    table.insert(S.alle, o)
    return o
end

local function zeilen(id)
    for _, e in codex.list() do
        if e.id == id then return string.split(e.text, "\n") end
    end
    return {}
end

local function suche(h)
    local best, weit = nil, 1e9
    for _, o in S.alle do
        local d = dist(flat(o.ort), flat(h.e.pos))
        if d < o.weit and d < weit and (not o.wenn or o.wenn()) then
            best, weit = o, d
        end
    end
    return best
end

local function beginne(h, o)
    audio:play("quest", { vol = 0.5 })
    h.e:look(v3(o.ort.x, h.e.pos.y + 1, o.ort.z))
    if o.tun then
        go(o.tun, o)
        return
    end
    codex.learn(o.eintrag)
    codex.read(o.eintrag)
    lesen = { o = o, t = 0, zeilen = zeilen(o.eintrag) }
    if o.danach then o.danach() end
end

function S.tick(h)
    nah = suche(h)
    if nah and not lesen and input:pressed("use") then
        input:consume("use")
        beginne(h, nah)
    elseif lesen and not lesen.zu then
        local weiter = input:pressed("use") or input:pressed("dodge") or input:pressed("attack")
        if lesen.t > 0.6 and weiter or dist(flat(lesen.o.ort), flat(h.e.pos)) > lesen.o.weit + 1.3 then
            lesen.zu = lesen.t
            h.e:look(nil)
        end
    end
    if lesen then
        lesen.t += time.real_dt
        if lesen.zu and lesen.t - lesen.zu > 0.5 then lesen = nil end
    end
end

-- Was in Reichweite ist, für Prüfläufe
function S.nah() return nah end
-- Wird gerade gelesen? Dann steht der Held still
function S.offen() return lesen ~= nil and not lesen.zu end
function S.liest() return lesen ~= nil end
function S.weg() nah, lesen = nil, nil end

local function text()
    local a = clamp(lesen.t / 0.6, 0, 1) * (if lesen.zu then clamp(1 - (lesen.t - lesen.zu) / 0.5, 0, 1) else 1)
    local y = 700
    ui:gradient(0, y - 190, ui.width, 190, { 0, 0, 0, 0 }, { 0, 0, 0, 0.72 * a }, true)
    ui:rect(0, y, ui.width, 1080 - y, { 0, 0, 0, 0.72 * a })
    ui:rect(ui.width / 2 - 34, y - 34, 68, 1.5, { 0.86, 0.72, 0.46, 0.7 * a })
    local gross = lesen.o.gross or 34
    for i, z in lesen.zeilen do
        local b = a * clamp((lesen.t - 0.25 - i * 0.55) / 0.8, 0, 1)
        ui:text(
            ui.width / 2,
            y + 28 + (i - 1) * 54,
            z,
            { size = gross, color = { 0.93, 0.91, 0.85, b }, align = 0.5, spacing = gross * 0.065, shadow = 0.8 }
        )
    end
end

function S.draw()
    if lesen then
        text()
    elseif nah and not A.sperre then
        local p = nah.ort
        local x, y, da = ui:project(v3(p.x, world:ground(p.x, p.z) + (nah.hoch or 1.5), p.z))
        if da then
            local b = A.taste(x - 40, y, "use", 0.95)
            ui:text(x - 40 + b + 12, y, tr(nah.wort), { size = 21, color = { 0.93, 0.92, 0.88, 0.95 }, shadow = 0.8 })
        end
    end
end

return S
