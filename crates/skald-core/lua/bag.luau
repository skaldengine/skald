-- Tasche, Ausrüstung und Werte aus items.toml. Stand: store.bag = { items = { [id] = zahl }, worn = { [platz] = id } }
local logic = require("skald/logic")
local B = {}
local bag = store.bag or { items = {}, worn = {} }
local known = {}
-- Ein Spielstand kann Dinge kennen, die es nicht mehr gibt
for id in bag.items do
    if not _story("item", id) then bag.items[id] = nil end
end
for slot, id in bag.worn do
    if not bag.items[id] then bag.worn[slot] = nil end
end

local function item(id)
    if known[id] == nil then known[id] = _story("item", id) or false end
    if not known[id] then
        error(`items.toml has no item '{id}'. Available: {table.concat(_story("item"), ", ")}`, 3)
    end
    return known[id]
end
local function put(id, n)
    store.bag = bag
    emit("item", { id = id, count = B.count(id), change = n })
end
B.item = item
function B.name(id) return tr("item." .. id .. ".name", nil, item(id).name) end
function B.text(id) return tr("item." .. id .. ".text", nil, item(id).text) end
function B.count(id)
    item(id)
    return bag.items[id] or 0
end
function B.has(id, n) return B.count(id) >= (n or 1) end
-- Gibt zurück, wie viele hineingepasst haben
function B.give(id, n)
    local have = B.count(id)
    local new = math.min(have + (n or 1), item(id).stack)
    if new > have then
        bag.items[id] = new
        put(id, new - have)
    end
    return new - have
end
-- Alles oder nichts
function B.take(id, n)
    n = n or 1
    local have = B.count(id)
    if have < n then return false end
    bag.items[id] = if have > n then have - n else nil
    if have == n then
        for slot, worn in bag.worn do
            if worn == id then bag.worn[slot] = nil end
        end
    end
    put(id, -n)
    return true
end
function B.use(id)
    if not B.has(id) then return false end
    local d = item(id)
    if d.slot then return B.wear(id) end
    if not d.use then return false end
    logic.run(d.use, "items.toml, '" .. id .. "'")
    if d.used then B.take(id) end
    emit("item_used", { id = id })
    return true
end
-- Anlegen, noch einmal legt es wieder ab
function B.wear(id)
    local d = item(id)
    if not d.slot or not B.has(id) then return false end
    bag.worn[d.slot] = if bag.worn[d.slot] == id then nil else id
    put(id, 0)
    emit("worn", { id = id, slot = d.slot, on = bag.worn[d.slot] == id })
    return true
end
function B.worn(slot) return bag.worn[slot] end
-- Summe eines Werts über alles, was man trägt
function B.stat(name)
    local v = 0
    for _, id in bag.worn do
        v += item(id).stats[name] or 0
    end
    return v
end
-- { id, name, text, count, kind, worn, icon }, nach Gruppe und Name
function B.list(kind)
    local out = {}
    for id, n in bag.items do
        local d = item(id)
        if not kind or d.kind == kind then
            local worn = d.slot ~= nil and bag.worn[d.slot] == id
            local e = { id = id, name = B.name(id), count = n, kind = d.kind }
            e.worn, e.icon, e.picture = worn, d.icon, d.picture
            table.insert(out, e)
        end
    end
    table.sort(out, function(a, b) return if a.kind == b.kind then a.name < b.name else a.kind < b.kind end)
    return out
end
logic.add("has", B.has)
logic.add("count", B.count)
logic.add("give", B.give)
logic.add("take", B.take)
logic.add("worn", B.worn)

return B
