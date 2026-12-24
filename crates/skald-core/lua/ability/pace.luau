-- Die Zeit der Fähigkeiten: abkühlen, erholen, Zustände auslaufen lassen, Vorgemerktes ausführen.
local desc = require("skald/ability/desc")
local buffs = require("skald/ability/buffs")
local kinds = require("skald/ability/kinds")
local shell = require("skald/arms/shell")
-- M: das Modul `skald/ability`
return function(M)
    local function step(u, dt)
        if not u.e.alive then return M.forget(u.e) end
        local s = u.s
        for n, c in s.cool do
            local a = desc.load(n)
            if c.n < a.charges then
                c.t -= dt
                if c.t <= 0 then
                    c.n += 1
                    c.t = if c.n < a.charges then c.t + u:stat("cooldown", a.cooldown) else 0
                end
            end
        end
        for g, t in s.wait do
            s.wait[g] = math.max(0, t - dt)
        end
        s.recover = math.max(0, s.recover - dt)
        for _, p in s.pools do
            p.since += dt
            if p.since >= p.wait then p.at = math.min(p.max, p.at + p.regen * dt) end
        end
        if s.dash then
            s.dash.left -= dt
            if s.dash.left <= 0 then s.dash = nil end
        end
        buffs.step(u, dt)
        M.advance(u, dt)
        if u.next and u.e.alive then
            local n = u.next
            n.left -= dt
            if n.left <= 0 then
                u.next = nil
            elseif u:can(n.name, n.o) then
                u:use(n.name, n.o)
            end
        end
    end
    -- Einen einzelnen oder alle. `skald/shooter` rechnet seine selbst
    M.step = step
    function M.others(dt)
        M.at = time.now
        for _, u in table.clone(M.list) do
            -- Mit dem Ding vergehen auch seine Zustände
            if not u.e.alive then M.forget(u.e) elseif not u.own then step(u, dt) end
        end
    end
    function M.update(dt)
        M.others(dt)
        M.world(dt)
    end
    -- Zonen und Geschosse gehören niemandem
    function M.world(dt)
        kinds.step(dt)
        shell.update(dt)
    end
    function M.clear()
        kinds.clear()
        shell.clear()
        for _, u in table.clone(M.list) do
            u:reset()
        end
    end
end
