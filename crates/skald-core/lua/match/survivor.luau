-- Wer übrig bleibt: jeder für sich oder in Trupps, niemand steht wieder auf, und jede Seite bekommt ihren Platz.
-- Stand: { standing = Seiten, die noch stehen, of = so viele waren es, place = { Seite → Platz } }.
-- Beschreibung in docs/en/matches.md#last-one-standing
return function(modes)
    local V = { title = "Last one standing", hint = "Stay alive until nobody else is left", once = true }
    modes.survivor = V
    function V.begin(g)
        local m = g.s.mode
        m.standing, m.of, m.place, m.last = 0, 0, {}, nil
    end
    -- Wer beim Start dabei ist, zählt. Wer später kommt, sieht erst einmal zu
    local function count(g)
        local m = g.s.mode
        for _, p in g.players do
            local side = g:side(p)
            if m.place[side] == nil then
                m.place[side] = 0
                m.of += 1
            end
        end
    end
    function V.kill(g, p, by)
        g.s.mode.last = g:side(p)
        if by and g:side(by) ~= g:side(p) then by.points += 1 end
    end
    function V.tick(g)
        local m = g.s.mode
        if m.of == 0 then count(g) end
        local up, n = {}, 0
        for _, p in g.players do
            local side = g:side(p)
            if p.alive and m.place[side] == 0 and not up[side] then
                up[side] = true
                n += 1
            end
        end
        -- Alle im selben Schritt: Es gewinnt, wer als Letzter fiel
        local first = if n == 1 then (next(up)) else nil
        if n == 0 and m.last and m.place[m.last] == 0 then first = m.last end
        local gone = {}
        for side, place in m.place do
            if place == 0 and not up[side] and side ~= first then table.insert(gone, side) end
        end
        table.sort(gone)
        m.standing = math.max(n, if first then 1 else 0)
        for _, side in gone do
            m.place[side] = m.standing + 1
            emit("match:place", { team = side, place = m.standing + 1, of = m.of })
        end
        if n > 1 then return end
        if first then m.place[first] = 1 end
        g:win(first, if m.of > 1 then "last" else "eliminated")
    end
    V.time = modes.elimination.time
    -- Platz einer Seite, nil = sie steht noch oder war nicht dabei
    function V.placed(g, side)
        local n = (g.s.mode.place or {})[side]
        return if n and n > 0 then n else nil
    end
end
