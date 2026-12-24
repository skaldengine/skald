-- Rucksack eines Spielers: was er trägt, wie viel hineingeht, benutzen und ablegen. Nur wo entschieden wird, ein
-- Mitspieler bekommt seinen als Nachricht. `p.bag` = { items = { Name → Stück }, extra = Plätze dazu, pack = woher,
-- found = { Waffe → true }, using = { item, left, whole } }. Beschreibung in docs/en/matches.md#a-backpack
local arms = require("skald/arms")
local items = require("skald/match/items")
local gear = require("skald/match/gear")
local B = {}

function B.room(g, p) return g.cfg.bag.room + p.bag.extra end
function B.count(p, name) return p.bag and p.bag.items[name] or 0 end
local function add(p, name, n)
    local all = p.bag.items
    n = (all[name] or 0) + n
    all[name] = if n > 0 then n else nil
end

-- Munition im Rucksack ist der Vorrat der Waffen, zu denen sie passt. Was inzwischen geladen wurde, fehlt danach dort
function B.sync(g, p)
    local a, b = p.s.arms, p.bag
    if b.arms ~= a then
        b.arms, b.seen = a, {}
    end
    for i, name in a.list do
        local feeds = items.ammo(g.cfg, name)
        if #feeds == 0 or arms.load(name).reserve < 0 then continue end
        local gone = if b.seen[name] then b.seen[name] - a.stock[i] else 0
        for _, n in feeds do
            local take = math.min(gone, b.items[n] or 0)
            if take > 0 then
                add(p, n, -take)
                gone -= take
            end
        end
    end
    -- Zwei Waffen können aus demselben Vorrat laden
    for i, name in a.list do
        local feeds = items.ammo(g.cfg, name)
        if #feeds == 0 or arms.load(name).reserve < 0 then continue end
        local sum = 0
        for _, n in feeds do
            sum += b.items[n] or 0
        end
        a.stock[i], b.seen[name] = sum, sum
    end
end

-- Ein neues Leben: die Ausrüstung aus der Partie-Datei und was [bag] start sagt
function B.fresh(g, p)
    if p.bag and (p.bag.lost or next(p.bag.found)) then g:dress(p, p.loadout) end
    local s, c = p.s, g.cfg.bag
    p.bag = { items = {}, extra = 0, pack = nil, found = {}, seen = {}, using = nil, pos = p.e.pos }
    s.s.armour = math.min(s.kit.armour or 0, c.armour)
    s.armour = c.armour
    for name, n in c.start do
        p.bag.items[name] = n
    end
    B.sync(g, p)
end
-- Gefundene Waffen, nach ihrer Stelle in der Hand
function B.found(p)
    local out = {}
    for i, name in p.s.arms.list do
        if p.bag.found[name] then table.insert(out, i) end
    end
    return out
end
-- Schießt sie, oder ist es nur eine Klinge?
function B.gun(name)
    local w = arms.load(name)
    return w.kind ~= "blade" and w.kind ~= "none"
end

-- Nehmen ----------------------------------------------------------------------
-- Wie viel von `n` Stück er davon nehmen kann. `asked`: Er hat die Taste gedrückt, sonst nur, was er brauchen kann
function B.takes(g, p, name, n, asked)
    local x = g.cfg.items[name]
    if x.kind == "weapon" then
        if table.find(p.s.arms.list, x.weapon) then return 0 end
        return if asked and g.cfg.bag.places > 0 or #B.found(p) < g.cfg.bag.places then 1 else 0
    end
    if x.kind == "room" then return if x.amount > p.bag.extra then 1 else 0 end
    if x.kind == "ammo" and not asked then
        local fits = false
        for _, w in x.fits do
            fits = fits or table.find(p.s.arms.list, w) ~= nil
        end
        if not fits then return 0 end
    end
    return math.min(n, items.space(g.cfg, p.bag.items, B.room(g, p), name))
end
-- Nimmt `n` Stück, bei einer Waffe mit so viel im Magazin. Gibt zurück, was er dafür hergibt: { name, n, mag } oder nil
function B.take(g, p, name, n, mag)
    local x, b, a = g.cfg.items[name], p.bag, p.s.arms
    if x.kind == "room" then
        local old = b.pack
        b.pack, b.extra = name, x.amount
        return old and { name = old, n = 1 }
    end
    if x.kind ~= "weapon" then
        add(p, name, n)
        B.sync(g, p)
        return nil
    end
    local mine, old, at = B.found(p), nil, nil
    if #mine >= g.cfg.bag.places then
        -- Getauscht wird, was er in der Hand hat, wenn er es gefunden hat, sonst die letzte
        at = if table.find(mine, a.at) then a.at else mine[#mine]
        old = B.give_up(g, p, a.list[at], true)
    end
    gear.put(p.s, at, x.weapon, mag)
    b.found[x.weapon] = true
    B.sync(g, p)
    -- Mit leeren Händen oder nur einer Klinge: gleich in die Hand
    if not B.gun(a.list[a.at]) and B.gun(x.weapon) then p.s:take(arms.load(x.weapon).slot) end
    return old
end

-- Hergeben ----------------------------------------------------------------------
-- Der Gegenstand zu einer Waffe
local function item_of(g, weapon)
    for name, x in g.cfg.items do
        if x.kind == "weapon" and x.weapon == weapon then return name end
    end
    return nil
end
-- Eine gefundene Waffe. `stays`: An ihre Stelle kommt gleich eine andere
function B.give_up(g, p, weapon, stays)
    local a, i = p.s.arms, table.find(p.s.arms.list, weapon)
    local name = item_of(g, weapon)
    if not i or not name or not p.bag.found[weapon] then return nil end
    local out = { name = name, n = 1, mag = a.mags[i] }
    p.bag.found[weapon], p.bag.seen[weapon] = nil, nil
    if not stays then p.s:drop(weapon) end
    return out
end
-- `n` Stück von etwas, oder die Waffe dieses Namens. Gibt zurück, was dann daliegt
function B.toss(g, p, name, n)
    local x = g.cfg.items[name]
    if not x then return nil end
    if x.kind == "weapon" then return B.give_up(g, p, x.weapon) end
    if x.kind == "room" then return nil end
    B.sync(g, p)
    n = math.min(math.floor(n), B.count(p, name))
    if n < 1 then return nil end
    add(p, name, -n)
    p.bag.seen = {}
    B.sync(g, p)
    return { name = name, n = n }
end
-- Alles, wenn jemand fällt oder geht
function B.empty(g, p)
    local out = {}
    B.sync(g, p)
    for name, n in p.bag.items do
        table.insert(out, { name = name, n = n })
    end
    for weapon in table.clone(p.bag.found) do
        -- Gefallen: Die Liste bleibt bis zum nächsten Leben, wie sie ist
        local w = B.give_up(g, p, weapon, true)
        if w then table.insert(out, w) end
        p.bag.lost = true
    end
    if p.bag.pack then table.insert(out, { name = p.bag.pack, n = 1 }) end
    table.sort(out, function(a, b) return a.name < b.name end)
    p.bag.items, p.bag.pack, p.bag.extra, p.bag.using, p.bag.seen = {}, nil, 0, nil, {}
    return out
end

-- Benutzen ----------------------------------------------------------------------
-- Hilft es ihm gerade?
function B.helps(g, p, name)
    local x, s = g.cfg.items[name], p.s
    if not x or B.count(p, name) < 1 or not p.alive or s.held then return false end
    if x.kind == "heal" then return s.f.hp < (if x.most > 0 then math.min(x.most, s.f.max_hp) else s.f.max_hp) - 0.5 end
    if x.kind ~= "armour" then return false end
    return s.s.armour < (if x.most > 0 then math.min(x.most, g.cfg.bag.armour) else g.cfg.bag.armour) - 0.5
end
function B.use(g, p, name)
    local b, x = p.bag, g.cfg.items[name]
    if not b or b.using or p.s.busy or not B.helps(g, p, name) then return false end
    b.using = { item = name, left = x.secs, whole = x.secs }
    p.s.busy = true
    emit("match:item", { p = p, item = name, what = "begins" })
    return true
end
function B.stop(p)
    if not p.bag or not p.bag.using then return end
    p.bag.using, p.s.busy = nil, false
end
local function using(g, p, dt)
    local b, s = p.bag, p.s
    local u = b.using
    if not u then return end
    -- Wer schießen will, bricht ab
    if s.arms.held or s.u:has("stun") or B.count(p, u.item) < 1 then return B.stop(p) end
    u.left -= dt
    if u.left > 0 then return end
    local x = g.cfg.items[u.item]
    B.stop(p)
    add(p, u.item, -1)
    if x.kind == "heal" then
        local most = if x.most > 0 then math.min(x.most, s.f.max_hp) else s.f.max_hp
        s.f.hp = math.max(s.f.hp, math.min(most, s.f.hp + x.amount))
    else
        local most = if x.most > 0 then math.min(x.most, g.cfg.bag.armour) else g.cfg.bag.armour
        s.s.armour = math.max(s.s.armour, math.min(most, s.s.armour + x.amount))
    end
    emit("match:item", { p = p, item = u.item, what = "used" })
end
function B.step(g, p, dt)
    if not p.bag or not p.alive then return end
    if p.e.alive then p.bag.pos = p.e.pos end
    B.sync(g, p)
    using(g, p, dt)
end

return B
