-- Lackierung aus `liveries/<name>.toml`: getauschte Materialien, Aufkleber und Startnummern. Aufkleber haften am Auto,
-- gehen durch jede Kurve des Blechs und kosten nichts, solange kein Auto welche hat.
--   require("skald/race/livery").apply(player, "stripes", { number = 7 })
local L = { applied = {} }
local FILE = { "title", "paint", "sticker", "number" }
local STICKER = { "material", "at", "from", "size", "deep", "spin", "tint", "alpha", "cell", "both" }
local NUMBER = { "material", "at", "from", "size", "deep", "spin", "tint", "alpha", "both", "gap" }
-- Woher er aufgeklebt wird: Richtung des Wurfs in den Achsen des Autos und die Drehung, mit der er aufrecht steht
local FROM = {
    left = { dir = v3(1, 0, 0), across = v3(0, 0, 1) },
    right = { dir = v3(-1, 0, 0), across = v3(0, 0, -1) },
    top = { dir = v3(0, -1, 0), across = v3(1, 0, 0) },
    front = { dir = v3(0, 0, 1), across = v3(-1, 0, 0) },
    rear = { dir = v3(0, 0, -1), across = v3(1, 0, 0) },
}
local MOST = 24

local function read(name)
    if type(name) == "table" then return name, "livery" end
    local d, file = data("liveries/" .. name), `liveries/{name}.toml`
    return d, file
end
local function check(t, list, what)
    for k in t do
        if not table.find(list, k) then error(`{what} has no key '{k}'. There are: {table.concat(list, ", ")}`, 0) end
    end
end
-- Wie weit das Bild gegen den Uhrzeigersinn gedreht werden muss, damit seine Breite entlang `across` liegt. Der
-- Renderer misst `spin` von der Achse aus, die er selbst wählt: dieselbe Rechnung wie Decal::place
local function upright(dir, across)
    local x = vector.cross(if math.abs(dir.y) <= 0.9 then UP else v3(0, 0, -1), dir * -1)
    x = vector.normalize(x)
    local y = vector.cross(dir * -1, x)
    return math.deg(math.atan2(vector.dot(across, y), vector.dot(across, x)))
end
-- Ein Vektor aus den Achsen des Autos in die Welt
local function turned(car, v) return car.right * v.x + car.up * v.y - car.forward * v.z end

local function stick(e, s, from, at, cell, size, file)
    local f = FROM[from]
    if not f then error(`{file}: from is '{from}', use left, right, top, front or rear`, 0) end
    local dir = turned(e.car, f.dir)
    local spin = upright(dir, turned(e.car, f.across)) + (s.spin or 0)
    fx:decal({
        on = e, material = s.material, pos = e.car:point(at), dir = dir, spin = spin, cell = cell, tint = s.tint,
        alpha = s.alpha, size = v3(size[1], size[2], s.deep or 0.5),
    })
end
-- Links und rechts dasselbe: gespiegelt am Auto, aber lesbar auf beiden Seiten
local function sides(s)
    local from, at = s.from or "top", v3(s.at[1], s.at[2], s.at[3])
    local all = { { from, at } }
    if s.both then
        local other = if from == "left" then "right" elseif from == "right" then "left" else from
        table.insert(all, { other, v3(-at.x, at.y, at.z) })
    end
    return all
end

-- o: { number = 7, keep = true: was schon klebt, bleibt }
function L.apply(e, name, o)
    assert(e and e.car, "livery.apply needs an entity that is a car")
    o = o or {}
    local d, file = read(name)
    check(d, FILE, file)
    if not o.keep then fx:clear_decals(0, e) end
    if d.paint then e:paint(d.paint) end
    local count = 0
    for i, s in d.sticker or {} do
        check(s, STICKER, `{file}: [[sticker]] {i}`)
        if not (s.material and s.at) then error(`{file}: [[sticker]] {i} needs material and at`, 0) end
        for _, side in sides(s) do
            stick(e, s, side[1], side[2], s.cell or 0, s.size or { 0.5, 0.5 }, file)
            count += 1
        end
    end
    -- Ziffern stehen als zehn Felder in einem Bild. Jede ist ein Aufkleber für sich
    local text = o.number and tostring(math.floor(o.number))
    for i, s in if text then d.number or {} else {} do
        check(s, NUMBER, `{file}: [[number]] {i}`)
        if not (s.material and s.at) then error(`{file}: [[number]] {i} needs material and at`, 0) end
        local size = s.size or { 0.22, 0.36 }
        local step = size[1] * (s.gap or 1)
        for _, side in sides(s) do
            local across = FROM[side[1]] and FROM[side[1]].across or v3()
            for k = 1, #text do
                local off = (k - (#text + 1) / 2) * step
                stick(e, s, side[1], side[2] + across * off, tonumber(string.sub(text, k, k)), size, file)
                count += 1
            end
        end
    end
    if count > MOST then print(`{file}: {count} stickers, only the last {MOST} stay on a car`) end
    L.applied[e] = { name = name, number = o.number }
end
-- Welche es gibt: { name, title }
function L.list()
    local out = {}
    for _, n in folder("liveries") do table.insert(out, { name = n, title = data("liveries/" .. n).title or n }) end
    return out
end
-- Zum Aussuchen: { number, back, changed = f(name) }
function L.menu(e, o)
    o = o or {}
    local values, now = {}, L.applied[e] and L.applied[e].name
    for _, l in L.list() do table.insert(values, { value = l.name, label = l.title }) end
    require("skald/menu").pick({ title = "Paint", values = values, value = now, back = o.back, pick = function(name)
        L.apply(e, name, { number = o.number })
        if o.changed then o.changed(name) end
        if o.back then o.back() end
    end })
end
return L
