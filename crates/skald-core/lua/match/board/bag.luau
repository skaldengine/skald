-- Anzeige zu Beute und Rucksack: was in der Nähe liegt, was die Taste nimmt, was man mit einer Taste benutzt, wie lange
-- es noch dauert, und der offene Rucksack.
local loot = require("skald/match/loot")
local bag = require("skald/match/bag")
local items = require("skald/match/items")
local hand = require("skald/match/loot/hand")
local keys = require("skald/shooter/keys")

return function(B, tools)
    local L, text, with, plate, diamond = B.look, B.text, B.with, tools.plate, tools.diamond
    -- Farben der Dinge am Boden, und auf wie viele Meter man Zeichen und Namen sieht
    L.loot = {
        ammo = { 0.96, 0.80, 0.42 }, heal = { 0.55, 0.95, 0.60 }, armour = { 0.55, 0.78, 1.0 },
        room = { 0.86, 0.70, 0.98 }, weapon = { 0.97, 0.97, 0.98 }, far = 16, near = 5,
    }
    -- Beschriftung der Taste, leer, wo das Spiel keine hat
    local function key_of(k)
        local name = `item_{k}`
        local t = if k <= 9 then ui:key(name) else ""
        return if t == string.upper(name) then "" else t
    end
    local function label(d, n) return if n > 1 then `{d.title} {n}` else d.title end
    -- Zeichen über allem in der Nähe, der Name erst ganz nah
    local function lying(g, p, all)
        for i, x in all do
            if i > 24 or not x.e.alive then continue end
            local d = g.cfg.items[x.name]
            local x0, y0, seen = B.project(x.pos + v3(0, 0.38, 0))
            if not seen then continue end
            local a = clamp((L.loot.far - x.far) / 4, 0, 1) * (if x.far > L.loot.near then 0.55 else 0.95)
            local c = L.loot[d.kind]
            diamond(x0, y0, if d.kind == "weapon" then 5.5 else 4, with(c, a), { 0, 0, 0, 0.5 * a })
            if x.far < L.loot.near then text(x0, y0 - 24, label(d, x.n), 15, with(c, a), 0.5) end
        end
    end
    -- Was die Taste jetzt täte. Was er im Gehen aufhebt, braucht keine
    local function offer(g, p, all)
        if p.s.ride then return end
        for _, x in all do
            if x.far > g.cfg.bag.reach or not x.e.alive then break end
            local d = g.cfg.items[x.name]
            if bag.takes(g, p, x.name, x.n, false) > 0 then continue end
            local key, what = ui:key(keys.name("use")), nil
            if bag.takes(g, p, x.name, x.n, true) > 0 then
                what = `{key}   Take {label(d, x.n)}`
                local mine = bag.found(p)
                if d.kind == "weapon" and #mine >= g.cfg.bag.places then
                    local a = p.s.arms
                    local at = if table.find(mine, a.at) then a.at else mine[#mine]
                    what = `{key}   {loot.title(a.list[at])} for {d.title}`
                end
            elseif d.kind ~= "weapon" and d.kind ~= "room" then
                what = `No room for {d.title}`
            end
            if what then return B.line(B.w / 2, B.h * 0.66, what, 20) end
        end
    end
    -- Was sich mit einer Taste benutzen lässt, über dem Leben
    local function quick(g, p)
        local size, x, y = 44, L.edge, B.h - L.edge - 162
        for k, name in g.cfg.uses do
            if k > 9 then break end
            local d, n = g.cfg.items[name], bag.count(p, name)
            local on = n > 0 and bag.helps(g, p, name)
            local c = with(L.loot[d.kind], if n < 1 then 0.25 elseif on then 1 else 0.6)
            plate(x, y, size, size, L.plate, 4)
            if d.icon ~= "" then
                ui:icon(d.icon, x + 9, y + 6, size - 18, c, 0.5)
            else
                text(x + size / 2, y + 12, string.sub(d.title, 1, 2), 19, c, 0.5)
            end
            if n > 0 then text(x + size - 4, y + size - 17, `{n}`, 15, L.ink, 1, { number = true }) end
            text(x + size / 2, y + size + 5, key_of(k), 13, L.dim, 0.5)
            x += size + 10
        end
    end
    local function progress(g, p)
        local u = p.bag.using
        if not u or u.whole == nil or u.whole <= 0 then return end
        local cx, cy = B.w / 2, B.h * 0.6
        ui:ring(cx, cy, 24, 5, 1, { 0, 0, 0, 0.4 })
        ui:ring(cx, cy, 24, 5, clamp(1 - u.left / u.whole, 0, 1), with(L.loot[g.cfg.items[u.item].kind], 1))
        text(cx, cy + 34, g.cfg.items[u.item].title, 17, L.ink, 0.5)
    end
    local function open(g, p)
        local rows = hand.rows(g, p)
        local w, h, row = 330, 78 + math.max(#rows, 1) * 32, 32
        local x, y = B.w - L.edge - w, B.h * 0.5 - h / 2
        plate(x, y, w, h, { 0.02, 0.025, 0.03, 0.78 }, 4)
        text(x + 18, y + 14, "Backpack", 22, L.ink)
        local room = bag.room(g, p)
        text(x + w - 18, y + 17, `{items.used(g.cfg, p.bag.items)} / {room}`, 18, L.dim, 1, { number = true })
        for k, r in rows do
            local ry = y + 48 + (k - 1) * row
            text(x + 18, ry, key_of(k), 14, L.dim)
            text(x + 52, ry - 2, r.title, 18, L.loot[r.kind])
            if r.kind ~= "weapon" then text(x + w - 18, ry - 2, `{r.n}`, 18, L.ink, 1, { number = true }) end
        end
        if #rows == 0 then text(x + 18, y + 46, "Empty", 17, L.dim) end
        text(x + 18, y + h - 24, "The keys put things down", 13, L.dim)
    end
    function B.bag(g, p)
        if not loot.on(g) or not p.bag or not p.alive or g.s.phase == "over" then return end
        local m = B.mind(p)
        -- Fünfmal je Sekunde nachsehen reicht, die Entfernung gilt so lange
        if not m.loot or time.now > m.loot.till or m.loot.till - time.now > 1 then
            m.loot = { till = time.now + 0.2, all = loot.around(g, p.e.pos, L.loot.far) }
        end
        lying(g, p, m.loot.all)
        offer(g, p, m.loot.all)
        quick(g, p)
        progress(g, p)
        if p.bag_open then open(g, p) end
    end
end
