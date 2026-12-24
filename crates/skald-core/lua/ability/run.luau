-- Effekte ausführen: wen sie treffen, wie stark, in welcher Reihenfolge. `skald/ability` sagt, wer zu wem gehört.
local buffs = require("skald/ability/buffs")
local kinds = require("skald/ability/kinds")
-- M: das Modul `skald/ability`, by_id: Nummer des Dings → was es kann
return function(M, by_id)
    local function foe(a, b)
        if a == b then return false end
        local s, t = M.team(a), M.team(b)
        return s == "" or s ~= t
    end
    local function fits(who, by, e)
        if who == "all" or not by then return true end
        if who == "other" then return e ~= by end
        if who == "friend" then return not foe(by, e) end
        return foe(by, e)
    end
    function kinds.near(pos, r, height)
        local out = {}
        for _, e in M.bodies() do
            if not M.alive(e) then continue end
            local d = e.pos.y - pos.y
            if dist(e.pos, pos) < r + 0.3 and d > -(height or r) and d < (height or r) then
                table.insert(out, e)
            end
        end
        return out
    end
    local function sees(a, b)
        local d = b - a
        local len = vector.magnitude(d)
        return len < 0.3 or not world:ray(a, d, len - 0.2)
    end

    -- Eine Liste von Effekten ausführen. o: { pos, dir, on, from, power, name, at, all, hit }
    function M.run(list, u, o)
        for _, e in list do
            -- Ein Effekt davor kann den Ausführenden oder das Ziel entfernt haben
            if o.at and e.at ~= o.at then continue end
            local by = u and u.e
            local function one(on, k)
                if on and not on.alive then on = nil end
                local pos = o.pos or (on and on.pos) or (by and by.alive and by.pos)
                if not pos then return end
                kinds[e.kind]({
                    by = by, u = u, on = on, pos = pos, dir = o.dir, from = o.from, name = o.name, desc = e,
                    over = o.over,
                    power = (o.power or 1) * e.power * (k or 1),
                })
            end
            if e.area.radius then
                local a = e.area
                local at = o.pos or (by and by.alive and by.pos)
                if not at then continue end
                if a.offset ~= 0 and o.dir then at += flat(o.dir) * a.offset end
                local got = {}
                for _, x in kinds.near(at, a.radius) do
                    if fits(a.who, by, x) and (not a.sight or sees(at + v3(0, 1, 0), x.pos + v3(0, 1, 0))) then
                        table.insert(got, { e = x, d = dist(at, x.pos) })
                    end
                end
                table.sort(got, function(p, q) return if p.d == q.d then p.e.id < q.e.id else p.d < q.d end)
                for i = 1, math.min(#got, a.most) do
                    one(got[i].e, lerp(1, a.edge, clamp(got[i].d / a.radius, 0, 1)))
                end
            elseif o.all then
                for _, x in o.all do
                    -- Schaden trifft Gegner, Hilfe Freunde
                    local who = if e.kind == "heal" or e.kind == "restore" then "friend" else "enemy"
                    if fits(if e.on ~= "target" and e.on ~= "" then e.on else who, by, x) then one(x) end
                end
            else
                local on = o.on or nil
                if e.on == "self" or (not on and e.on == "" and not o.hit) then on = by end
                one(on)
            end
        end
    end
    kinds.run, kinds.of = M.run, M.of
    kinds.hurt = function(e, n, x)
        local u = M.of(e, true)
        if u then n = buffs.soften(u, n, x.desc.type) end
        if n > 0 then M.hurt(e, n, x) end
    end
    kinds.mend = function(e, n, x) M.heal(e, n, x) end
    buffs.run = function(list, u, by, stacks)
        if not u.e.alive then return end
        local who = by_id[by]
        M.run(list, who or u, { on = u.e, power = stacks, pos = u.e.pos, over = true })
    end
    return foe, sees
end
