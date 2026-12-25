local logic = require("skald/logic")
local whose = require("skald/whose")
local B = { rules = _story("bag"), fresh = {}, droppable = false }
local Pack = {}
Pack.__index = Pack
local known, packs = {}, {}

local function item(id)
    if known[id] == nil then known[id] = _story("item", id) or false end
    if not known[id] then
        error(`items.toml has no item '{id}'. Available: {table.concat(_story("item"), ", ")}`, 3)
    end
    return known[id]
end
B.item = item
function B.name(id) return tr("item." .. id .. ".name", nil, item(id).name) end
function B.text(id) return tr("item." .. id .. ".text", nil, item(id).text) end

local function make(name, rules, saved)
    local p = setmetatable({ name = name, rules = rules, free = name ~= "" }, Pack)
    p.items, p.worn = {}, {}
    for id, n in (saved or { items = rules.items }).items do
        if _story("item", id) then p.items[id] = n end
    end
    for slot, id in saved and saved.worn or {} do
        if p.items[id] then p.worn[slot] = id end
    end
    packs[name] = p
    return p
end
function B.of(name, rules)
    if packs[name] then return packs[name] end
    local player = string.sub(name, 1, 2) == "p:"
    rules = rules or (if player then B.rules else B.rules.box[name]) or {}
    rules = { weight = rules.weight or 0, places = rules.places or 0, items = rules.items or {} }
    local p = make(name, rules, whose.get("bag", name))
    p.free = not player
    return p
end
local mine = make("", B.rules, store.bag)
B.mine = mine
local function now() return packs[whose.now] or B.of(whose.now) end
B.now = now

local function keep(p) whose.put("bag", p.name, { items = p.items, worn = p.worn }) end
local function put(p, id, n)
    keep(p)
    if p == mine then
        if n > 0 then B.fresh[id] = true end
        emit("item", { id = id, count = p:count(id), change = n })
    else
        emit("bag", { bag = p.name, id = id, count = p:count(id), change = n })
    end
end

function Pack:count(id)
    item(id)
    return self.items[id] or 0
end
function Pack:has(id, n) return self:count(id) >= (n or 1) end
function Pack:weight()
    local w = 0
    for id, n in self.items do
        w += item(id).weight * n
    end
    return w
end
function Pack:limit()
    local w = self.rules.weight
    if w <= 0 or self.free then return w end
    if #_story("skill") > 0 then w += whose.as(self.name, require("skald/skills").stat, "carry") end
    return w + self:stat("carry")
end
function Pack:room(id)
    if id == B.rules.money then return 1e6 end
    local d, have = item(id), self:count(id)
    local n, why = if self.free then 1e6 else math.max(d.stack - have, 0), "stack"
    local places, limit = self.rules.places, self:limit()
    if places > 0 and have == 0 then
        local used = 0
        for i in self.items do
            used += if i == B.rules.money then 0 else 1
        end
        if used >= places then return 0, "places" end
    end
    if limit > 0 and d.weight > 0 then
        local fit = math.max(math.floor((limit - self:weight()) / d.weight + 1e-4), 0)
        if fit < n then
            n, why = fit, "weight"
        end
    end
    return n, why
end
function Pack:give(id, n)
    n = n or 1
    local room, why = self:room(id)
    local new = math.min(room, n)
    if new > 0 then
        self.items[id] = self:count(id) + new
        put(self, id, new)
    end
    return new, if new < n then why else nil
end
function Pack:take(id, n)
    n = n or 1
    local have = self:count(id)
    if have < n then return false end
    self.items[id] = if have > n then have - n else nil
    if have == n then
        for slot, worn in self.worn do
            if worn == id then self.worn[slot] = nil end
        end
    end
    put(self, id, -n)
    return true
end
function Pack:move(to, id, n)
    n = math.min(n or 1, self:count(id))
    if n <= 0 then return 0 end
    if item(id).key and not self.free then return 0, "key" end
    local room, why = to:room(id)
    local go = math.min(room, n)
    if go <= 0 then return 0, why end
    self:take(id, go)
    to:give(id, go)
    return go, if go < n then why else nil
end
function Pack:fits(add, out)
    local was = self.items
    self.items = table.clone(was)
    for id, n in out or {} do
        local left = self:count(id) - n
        self.items[id] = if left > 0 then left else nil
    end
    local ok, reason = true, nil
    for id, n in add do
        local room, why = self:room(id)
        if room < n then
            ok, reason = false, why
            break
        end
        self.items[id] = self:count(id) + n
    end
    self.items = was
    return ok, reason
end
function Pack:use(id)
    if not self:has(id) then return false end
    local d = item(id)
    if d.slot then return self:wear(id) end
    if not d.use then return false end
    whose.as(self.name, logic.run, d.use, "items.toml, '" .. id .. "'")
    if d.used then self:take(id) end
    emit("item_used", { id = id, bag = self.name })
    return true
end
function Pack:wear(id)
    local d = item(id)
    if not d.slot or not self:has(id) then return false end
    self.worn[d.slot] = if self.worn[d.slot] == id then nil else id
    put(self, id, 0)
    emit("worn", { id = id, slot = d.slot, on = self.worn[d.slot] == id, bag = self.name })
    return true
end
function Pack:drop(id, n)
    n = math.min(n or 1, self:count(id))
    if n <= 0 or item(id).key then return false end
    self:take(id, n)
    emit("dropped", { id = id, count = n, bag = self.name })
    return true
end
function Pack:stat(name)
    local v = 0
    for _, id in self.worn do
        v += item(id).stats[name] or 0
    end
    return v
end
function Pack:list(kind)
    local out = {}
    for id, n in self.items do
        local d = item(id)
        if not kind or d.kind == kind then
            local worn = d.slot ~= nil and self.worn[d.slot] == id
            local e = { id = id, name = B.name(id), count = n, kind = d.kind }
            e.worn, e.icon, e.picture, e.rare = worn, d.icon, d.picture, d.rare
            table.insert(out, e)
        end
    end
    table.sort(out, function(a, b) return if a.kind == b.kind then a.name < b.name else a.kind < b.kind end)
    return out
end
function Pack:set(items, worn)
    local was = self.items
    self.items, self.worn = items, worn
    keep(self)
    local all = table.clone(was)
    for id, n in items do
        all[id] = n
    end
    for id in all do
        local change = (items[id] or 0) - (was[id] or 0)
        if change ~= 0 then put(self, id, change) end
    end
end

for _, k in {
    "count", "has", "weight", "limit", "room", "give", "take", "use", "wear", "drop", "stat", "list", "fits",
} do
    B[k] = function(...)
        local p = now()
        return p[k](p, ...)
    end
end
function B.worn(slot) return now().worn[slot] end
function B.slots()
    if #B.rules.slots > 0 then return B.rules.slots end
    local out = {}
    for _, id in _story("item") do
        local s = item(id).slot
        if s and not table.find(out, s) then table.insert(out, s) end
    end
    table.sort(out)
    return out
end
for _, k in { "has", "count", "give", "take", "worn" } do
    logic.add(k, B[k])
end
require("skald/carry").pack = B

return B
