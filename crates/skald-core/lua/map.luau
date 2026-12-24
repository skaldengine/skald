-- Karte einer Szene aus maps/<szene>.toml: gemalt von der Engine oder ein eigenes Bild, mit Nebel, Orten, die man
-- entdeckt, und einem Wegpunkt. map.open() zeigt sie groß, map.mini.on = true klein in der Ecke.
-- Stand in store._maps[szene] = { fog = { zeilen }, found = { [ort] = true }, way = { x, y, z } }
local logic = require("skald/logic")
local who = require("skald/who")
local Q = require("skald/quests")
local U = require("skald/ui")
local C = U.color
local X = { figure = nil, mini = { on = false, size = 210, span = 70, corner = "top right" } }
local scene = world.scene
local d = _story("map", scene)
local kept = (store._maps or {})[scene] or {}
local found = kept.found or {}
-- Nebel: je Zeile Zahlen von 0 bis 15, jede für vier Felder
local fog, wide, high, seen, stale = nil, 0, 0, 0, true
local BITS = { 8, 4, 2, 1 }

local function size() return d.to[1] - d.from[1], d.to[2] - d.from[2] end
local function count(n) return (n // 8) + (n // 4) % 2 + (n // 2) % 2 + n % 2 end
local function setup()
    fog, seen = nil, 0
    if not d or d.fog <= 0 then return end
    local sx, sz = size()
    local cell = math.max(sx, sz) / 128
    wide = math.max(math.floor(sx / cell / 4 + 0.5), 1) * 4
    high = math.max(math.floor(sz / cell + 0.5), 1)
    fog = {}
    -- Die Karte kann seit dem Spielstand größer geworden sein, dann beginnt der Nebel von vorn
    local old = kept.fog
    local same = old and #old == high and #old[1] * 4 == wide
    for y = 1, high do
        local row = table.create(wide // 4, 0)
        for x = 1, if same then wide // 4 else 0 do
            row[x] = tonumber(string.sub(old[y], x, x), 16) or 0
            seen += count(row[x])
        end
        fog[y] = row
    end
end
-- Ohne Datei: map.define({ picture = "map_camp", from = { x, z }, to = { x, z }, fog = 20, place = { … } })
local PLAIN = { title = "", cut = 2.2, contour = 0, walls = true, size = 768, fog = 0 }
function X.define(raw)
    d = table.clone(raw)
    for k, v in PLAIN do
        if d[k] == nil then d[k] = v end
    end
    d.place = d.place or {}
    setup()
end
if d then setup() end
function X.desc() return d end
function X.has() return d ~= nil end
function X.title() return if d then tr("map." .. scene, nil, d.title) else "" end

-- Anteil von links und von oben
function X.uv(p)
    local sx, sz = size()
    return (p.x - d.from[1]) / sx, (p.z - d.from[2]) / sz
end
function X.pos(u, v)
    local sx, sz = size()
    local x, z = d.from[1] + u * sx, d.from[2] + v * sz
    local y = d.floor or world:ground(x, z)
    -- Ohne Gelände liegt der Boden unendlich tief
    return v3(x, if y < -1e4 then 0 else y, z)
end
-- Name des Bilds für ui:image. Gemalt wird beim ersten Mal, map.redraw() malt nach einem Umbau neu
local drawn = false
function X.redraw() drawn = false end
function X.image()
    if d.picture then return d.picture end
    if not drawn then
        local o = { from = d.from, to = d.to, size = d.size, floor = d.floor, cut = d.cut, contour = d.contour }
        o.walls = d.walls
        for _, n in { "land", "high", "water", "road", "wall", "line" } do
            o[n] = C["map_" .. n]
        end
        _chart.draw(scene, o)
        drawn = true
    end
    return "chart:" .. scene
end
local function rows()
    local out = table.create(high)
    for y, row in fog do
        local s = table.create(#row)
        for x, n in row do
            s[x] = string.format("%x", n)
        end
        out[y] = table.concat(s)
    end
    return out
end
-- Bild des Nebels, nil = es gibt keinen
function X.veil()
    if not fog then return nil end
    if stale then
        _chart.fog(scene .. ":fog", rows(), C.map_fog)
        stale = false
    end
    return "chart:" .. scene .. ":fog"
end
-- Aufdecken: rund um eine Stelle. map.reveal() ohne alles deckt die ganze Karte auf
function X.reveal(p, metres)
    if not fog then return end
    local sx, sz = size()
    local cx, cz = sx / wide, sz / high
    local r = metres or math.huge
    local px, pz = if p then p.x - d.from[1] else 0, if p then p.z - d.from[2] else 0
    local y0, y1 = math.max(math.floor((pz - r) / cz), 0), math.min(math.ceil((pz + r) / cz), high - 1)
    local x0, x1 = math.max(math.floor((px - r) / cx), 0), math.min(math.ceil((px + r) / cx), wide - 1)
    for y = y0, y1 do
        local row, dz = fog[y + 1], (y + 0.5) * cz - pz
        for x = x0, x1 do
            local dx = (x + 0.5) * cx - px
            if dx * dx + dz * dz > r * r then continue end
            local k, bit = x // 4 + 1, BITS[x % 4 + 1]
            if (row[k] // bit) % 2 == 0 then
                row[k] += bit
                seen += 1
                stale = true
            end
        end
    end
end
-- Wie viel man gesehen hat, 0 bis 1
function X.explored() return if fog then seen / (wide * high) else 1 end
-- Kennt man diese Stelle?
function X.known(p)
    if not fog then return true end
    local u, v = X.uv(p)
    local x, y = math.floor(u * wide), math.floor(v * high)
    if x < 0 or y < 0 or x >= wide or y >= high then return false end
    return (fog[y + 1][x // 4 + 1] // BITS[x % 4 + 1]) % 2 == 1
end

-- Orte ------------------------------------------------------------------------
local function spot(at)
    if type(at) == "string" then
        local e = world:find(at)
        return e and e.pos
    end
    return if type(at) == "table" and type(at[1]) == "number" then v3(at[1], at[2], at[3]) else nil
end
local function place(id)
    for _, p in if d then d.place else {} do
        if p.id == id then return p end
    end
    error(`maps/{scene}.toml has no [[place]] with id = "{id}"`, 3)
end
function X.discovered(id) return place(id).known or found[id] == true end
function X.discover(id)
    if X.discovered(id) then return false end
    found[id] = true
    local p = place(id)
    emit("place", { id = id, name = tr(`map.{scene}.{id}`, nil, p.name), scene = scene })
    return true
end
-- Alle bekannten: { id, name, text, pos, icon }
function X.places()
    local out = {}
    for _, p in if d then d.place else {} do
        local pos = (p.known or found[p.id]) and spot(p.at)
        if not pos or p.when and not logic.check(p.when, `maps/{scene}.toml`) then continue end
        table.insert(out, {
            id = p.id, name = tr(`map.{scene}.{p.id}`, nil, p.name), pos = pos, icon = p.icon or "mark",
            text = tr(`map.{scene}.{p.id}.text`, nil, p.text),
        })
    end
    return out
end
-- Wegpunkt, auch am Kompass. nil nimmt ihn weg
function X.mark(p)
    Q.way = p
    emit("waypoint", { pos = p })
end
if kept.way then Q.way = v3(kept.way[1], kept.way[2], kept.way[3]) end
logic.add("discovered", X.discovered)
logic.add("discover", X.discover)

function X.who()
    if X.figure and X.figure.alive then return X.figure end
    local p = who.all()[1]
    return p and p.e
end
local wait_for, last = 0, nil
on_tick(function(dt)
    wait_for -= dt
    if not d or wait_for > 0 then return end
    wait_for = 0.2
    local e = X.who()
    if not e then return end
    local p = e.pos
    if fog and (not last or vector.magnitude(flat(p - last)) > d.fog * 0.04) then
        X.reveal(p, d.fog)
        last = p
    end
    for _, o in d.place do
        if o.known or found[o.id] then continue end
        local at = spot(o.at)
        local near = o.near or if d.fog > 0 then d.fog * 0.7 else 12
        if not at or vector.magnitude(flat(at - p)) > near then continue end
        if not o.when or logic.check(o.when, `maps/{scene}.toml`) then X.discover(o.id) end
    end
    if Q.way and vector.magnitude(flat(Q.way - p)) < 3 then X.mark(nil) end
end)
local function keep()
    if not d then return end
    local all, w = store._maps or {}, Q.way
    all[scene] = { found = found, fog = fog and rows(), way = w and { w.x, w.y, w.z } }
    store._maps = all
end
on("saving", keep)
on("_leaving", keep)

function X.open() require("skald/map/page").open() end
require("skald/map/mini")(X)

return X
