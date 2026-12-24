-- Händler aus shops/<id>.toml: Vorrat, Preise, Geld des Händlers. shop.open("mara") zeigt die Seite.
-- Stand in store._shops: { [id] = { left = { [ding] = zahl }, purse = zahl, since = gespielte sekunden } }.
-- Der Vorrat gehört allen Spielern gemeinsam, bezahlt wird aus der Tasche, um die es gerade geht (skald/whose).
local logic = require("skald/logic")
local bag = require("skald/bag")
local save = require("skald/save")
local S = {}
local known = {}
local function shop(id)
    known[id] = known[id] or _story("shop", id)
        or error(`there is no shops/{id}.toml. Available: {table.concat(_story("shop"), ", ")}`, 3)
    return known[id]
end
S.desc = shop
local state = store._shops or {}
local function put() store._shops = state end
S.state, S.keep = function() return state end, put
function S.set(id, s) state[id] = s end

function S.money(id)
    return shop(id).money or bag.rules.money
        or error(`shops/{id}.toml: say with money = "…" what one pays with, or write it into bag.toml`, 3)
end
-- Der Stand, nach `restock` Sekunden wieder voll
local function now(id)
    local d, s = shop(id), state[id]
    if not s or d.restock > 0 and save.played - s.since > d.restock then
        s = { left = {}, purse = d.purse, since = save.played }
        for _, e in d.stock do
            if e.count then s.left[e.item] = e.count end
        end
        state[id] = s
        put()
    end
    return s
end
S.now = now
local function entry(id, item)
    for _, e in shop(id).stock do
        if e.item == item then return e end
    end
    return nil
end
-- Was der Spieler für eines zahlt
function S.price(id, item)
    local e = entry(id, item)
    return if e and e.price then e.price else math.max(math.ceil(bag.item(item).value * shop(id).sells - 1e-4), 1)
end
-- Was er dafür bekommt: nie mehr, als es ihn wieder kosten würde. nil = der Händler will es nicht
function S.pays(id, item)
    local d, i = shop(id), bag.item(item)
    if d.buys <= 0 or i.value <= 0 or i.key or item == S.money(id) then return nil end
    if #d.kinds > 0 and not table.find(d.kinds, i.kind) then return nil end
    return math.min(math.floor(i.value * d.buys + 1e-4), S.price(id, item))
end
-- { id, name, count (nil = unbegrenzt), price }: erst, was in der Datei steht, dann, was der Spieler verkauft hat
function S.stock(id)
    local out, s, seen = {}, now(id), {}
    local function add(item, count)
        local i = bag.item(item)
        table.insert(out, {
            id = item, name = bag.name(item), count = count, price = S.price(id, item), kind = i.kind, icon = i.icon,
            picture = i.picture, rare = i.rare,
        })
    end
    for _, e in shop(id).stock do
        seen[e.item] = true
        if e.when and not logic.check(e.when, `shops/{id}.toml`) then continue end
        if not e.count or (s.left[e.item] or 0) > 0 then add(e.item, if e.count then s.left[e.item] else nil) end
    end
    local more = {}
    for item, n in s.left do
        if not seen[item] and n > 0 and _story("item", item) then table.insert(more, item) end
    end
    table.sort(more)
    for _, item in more do
        add(item, s.left[item])
    end
    return out
end
local function offered(id, item)
    for _, e in S.stock(id) do
        if e.id == item then return e end
    end
    return nil
end
function S.buy(id, item, n)
    n = math.floor(n or 1)
    local e, p, money = offered(id, item), bag.now(), S.money(id)
    if not e or n < 1 or e.count and e.count < n then return false, "gone" end
    local cost = e.price * n
    if not p:has(money, cost) then return false, "money" end
    local ok, why = p:fits({ [item] = n }, { [money] = cost })
    if not ok then return false, why end
    p:take(money, cost)
    p:give(item, n)
    local s = now(id)
    if e.count then s.left[item] = e.count - n end
    if s.purse then s.purse += cost end
    put()
    emit("traded", { shop = id, item = item, count = n, money = -cost })
    return true
end
function S.sell(id, item, n)
    n = math.floor(n or 1)
    local p, money, each, s = bag.now(), S.money(id), S.pays(id, item), now(id)
    if not each then return false, "kind" end
    if n < 1 or not p:has(item, n) then return false, "needs" end
    if s.purse and s.purse < each * n then return false, "purse" end
    local ok, why = p:fits({ [money] = each * n }, { [item] = n })
    if not ok then return false, why end
    p:take(item, n)
    if each > 0 then p:give(money, each * n) end
    local e = entry(id, item)
    -- Was er unbegrenzt hat, zählt niemand
    if not e or e.count then s.left[item] = (s.left[item] or 0) + n end
    if s.purse then s.purse -= each * n end
    put()
    emit("traded", { shop = id, item = item, count = -n, money = each * n })
    return true
end
function S.open(id) require("skald/shop/page").open(id) end

return S
