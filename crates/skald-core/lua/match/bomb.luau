-- Bombe legen und entschärfen. Angreifer gewinnen mit dem Knall oder wenn vorher kein Verteidiger mehr steht.
local thing = require("skald/match/thing")
local BACK = { at = v3(0, -0.10, 0.24), rot = v3(180, 0, 0) }
return function(modes)
    local B = { title = "Demolition", hint = "Plant the charge, or stop them", needs = "site", once = true }
    modes.bomb = B
    local function attackers(g)
        local a = g.cfg.attack
        return if g.s.swapped then modes.other(g, a) else a
    end
    B.attackers = attackers
    local function give(g)
        local all = {}
        for _, p in g.players do
            if p.team == attackers(g) then table.insert(all, p) end
        end
        local p = all[math.random(math.max(#all, 1))]
        return p and p.key or ""
    end
    function B.begin(g)
        local m = g.s.mode
        m.state, m.by, m.pos, m.k, m.site, m.fuse, m.plan = "carried", give(g), v3(), 0, 0, 0, math.random(#g.cfg.site)
        for _, p in g.players do
            p.s.carries, p.s.busy = if p.key == m.by then "bomb" else nil, false
        end
    end
    -- Geht der Träger im Stillstand, bekommt sie ein anderer. Später bleibt sie liegen, wo er war
    function B.left(g, p)
        local m = g.s.mode
        if m.state ~= "carried" or m.by ~= p.key then return end
        if g.s.phase == "freeze" then m.by = give(g) elseif p.e.alive then m.pos = p.e.pos end
    end
    local function who(g, key)
        for _, p in g.players do
            if p.key == key then return p end
        end
        return nil
    end
    local function site_at(g, pos)
        for i, x in g.cfg.site do
            if modes.inside(x, pos) then return i end
        end
        return nil
    end
    -- Verloren oder scharf liegt sie da, sonst trägt sie jemand
    local function model(g)
        local m = g.s.mode
        local lies = m.state == "lost" or m.state == "planted" or m.state == "defused"
        local by = m.state == "carried" and who(g, m.by) or nil
        thing(g, 1, g.cfg.bomb.model, if lies and not m.veiled then m.pos else nil, by, BACK)
    end
    function B.show(g)
        for _, p in g.players do
            p.s.carries = if g.s.mode.state == "carried" and p.key == g.s.mode.by then "bomb" else nil
        end
        model(g)
    end
    function B.tick(g, dt)
        local m, c = g.s.mode, g.cfg.bomb
        local att = attackers(g)
        local def = modes.other(g, att)
        if m.state == "carried" then
            local p = who(g, m.by)
            if not p or not p.alive then
                m.state, m.by, m.k = "lost", "", 0
                if p then
                    p.s.carries, p.s.busy = nil, false
                end
            else
                m.pos = p.e.pos
                local i = site_at(g, m.pos)
                if i and p.s.using then
                    p.s.busy = true
                    m.k += dt / c.plant
                    if m.k >= 1 then
                        m.state, m.site, m.fuse, m.k = "planted", i, c.fuse, 0
                        p.s.busy, p.s.carries = false, nil
                        p.points += 5
                        emit("match:bomb", { p = p, what = "planted", site = g.cfg.site[i].name, pos = m.pos })
                    end
                else
                    m.k, p.s.busy = 0, false
                end
            end
        elseif m.state == "lost" then
            for _, p in g.players do
                if p.alive and p.team == att and dist(p.e.pos, m.pos) < 1.3 then
                    m.state, m.by, p.s.carries = "carried", p.key, "bomb"
                    emit("match:bomb", { p = p, what = "taken", pos = m.pos, only = att })
                    break
                end
            end
        elseif m.state == "planted" then
            m.fuse -= dt
            local hand
            for _, p in g.players do
                local at = p.alive and p.team == def and dist(p.e.pos, m.pos) < 1.5
                if at and p.s.using and not hand then hand = p end
                if p.team == def then p.s.busy = false end
            end
            if hand then
                hand.s.busy = true
                m.k += dt / c.defuse
                if m.k >= 1 then
                    m.state, hand.s.busy = "defused", false
                    hand.points += 5
                    emit("match:bomb", { p = hand, what = "defused", pos = m.pos })
                    return g:win(def, "defused")
                end
            else
                m.k = 0
            end
            if m.fuse <= 0 then
                m.state = "gone"
                emit("match:bomb", { what = "exploded", pos = m.pos })
                local b = { radius = c.radius, damage = c.damage, edge = 0.05, push = 12, own = 1 }
                require("skald/shooter/fire").blast(m.pos + v3(0, 0.4, 0), b, nil, "bomb")
                return g:win(att, "exploded")
            end
        end
        model(g)
        if g:alive_in(def) == 0 then return g:win(att, "eliminated") end
        if g:alive_in(att) == 0 and m.state ~= "planted" then return g:win(def, "eliminated") end
    end
    -- Verteidiger erfahren nicht, wer sie trägt, wohin sie soll und wo sie liegt, bis einer von ihnen dort steht
    function B.secret(g, team)
        local m = g.s.mode
        if team == attackers(g) or m.state ~= "carried" and m.state ~= "lost" then return m end
        for _, p in if m.state == "lost" then g.players else {} do
            if p.alive and p.team == team and dist(p.e.pos, m.pos) < 25 then
                local from, to = p.s:eye(), m.pos + v3(0, 0.4, 0)
                if not world:ray(from, to - from, vector.magnitude(to - from) - 0.3) then
                    m = table.clone(m)
                    m.plan = 0
                    return m
                end
            end
        end
        m = table.clone(m)
        m.by, m.pos, m.plan, m.k, m.veiled = "", v3(), 0, 0, true
        return m
    end
    -- Nach der Zeit gewinnen die Verteidiger, außer die Lunte brennt schon
    function B.time(g)
        if g.s.mode.state == "planted" then
            g.s.clock = g.s.mode.fuse
            return false
        end
        return modes.other(g, attackers(g))
    end
    function B.kill(g, p, by)
        if by and by.team ~= p.team then by.points += 1 end
    end
    function B.goal(g, p)
        local m = g.s.mode
        local att = p.team == attackers(g)
        local plan = g.cfg.site[m.plan]
        if m.state == "planted" then
            if att then return { pos = m.pos, radius = 9, why = "guards the charge", hold = true } end
            local late = m.fuse < g.cfg.bomb.defuse + 12
            return { pos = m.pos, radius = 1.2, use = true, why = "defuses", urgent = late }
        end
        if att then
            if m.by == p.key then
                return { pos = plan.pos, radius = 1.5, use = true, why = `plants at {plan.name}`, urgent = true }
            end
            if m.state == "lost" then
                return { pos = m.pos, radius = 0.6, why = "fetches the charge", urgent = true }
            end
            return { pos = plan.pos, radius = 6, why = `clears {plan.name}` }
        end
        local x = g.cfg.site[g:rank(p) % #g.cfg.site + 1]
        return { pos = x.pos, radius = 7, why = `guards {x.name}`, hold = true }
    end
    function B.marks(g, p)
        local m, out = g.s.mode, {}
        if m.state == "planted" then
            local left = `{math.ceil(m.fuse)}`
            return {
                { pos = m.pos + v3(0, 1.4, 0), icon = "bomb", side = attackers(g), k = m.k, busy = true, text = left },
            }
        end
        for _, x in g.cfg.site do
            table.insert(out, { pos = x.pos + v3(0, 2, 0), text = x.name, side = "", k = 0 })
        end
        if m.state == "lost" and p and p.team == attackers(g) then
            table.insert(out, { pos = m.pos + v3(0, 1, 0), icon = "bomb", side = p.team, k = 0 })
        end
        return out
    end
end
