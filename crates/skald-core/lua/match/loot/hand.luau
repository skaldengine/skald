-- Der eigene Rucksack: Tasten und die Zeilen, die er offen zeigt.
local keys = require("skald/shooter/keys")
local H = {}

-- Zeilen des offenen Rucksacks: erst, was in den Plätzen steckt, dann die gefundenen Waffen
function H.rows(g, p)
    local out = {}
    if not p.bag then return out end
    for name, n in p.bag.items do
        local d = g.cfg.items[name]
        if d then table.insert(out, { name = name, title = d.title, n = n, one = math.min(n, d.n), kind = d.kind }) end
    end
    table.sort(out, function(a, b)
        if a.kind ~= b.kind then return a.kind < b.kind end
        return a.name < b.name
    end)
    for name, d in g.cfg.items do
        if d.kind == "weapon" and p.bag.found[d.weapon] then
            table.insert(out, { name = name, title = d.title, n = 1, one = 1, kind = "weapon" })
        end
    end
    return out
end
-- Tasten dessen, der hier sitzt. Mit offenem Rucksack legen `item_1` … ab, sonst benutzen sie
function H.keys(g, p)
    local i = p.s.seat and p.s.seat.input
    if not i or not p.alive then return end
    if keys.pressed(i, "bag") then p.bag_open = not p.bag_open end
    local rows = if p.bag_open then H.rows(g, p) else nil
    for k = 1, 9 do
        if not keys.pressed(i, `item_{k}`) then continue end
        if rows then
            if rows[k] then g:toss(rows[k].name, rows[k].one, p) end
        elseif g.cfg.uses[k] then
            g:use(g.cfg.uses[k], p)
        end
    end
end

return H
