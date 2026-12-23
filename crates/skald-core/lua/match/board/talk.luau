-- Anzeige der Partie: Punkte, Uhr, Liste der Besiegten, große Worte, Tafel der Spieler.
return function(B, tools)
    local L, text, plate, with, style = B.look, B.text, tools.plate, B.with, tools.style
    local clock = tools.clock
    -- Punkte und Uhr oben in der Mitte
    function B.score(g, p)
        local cx, y = ui.width / 2, 26
        local s, c = g.s, g.cfg
        local t = if s.phase == "live" and c.time <= 0 then "" elseif s.overtime then "+" else clock(s.clock)
        plate(cx - 52, y, 104, 44, L.plate, 3)
        text(cx, y + 11, t, 24, if s.clock < 10 and s.phase == "live" then L.bad else L.ink, 0.5, { number = true })
        local function side(name, dir)
            local col = g:color(name)
            local x = cx + dir * 58
            local w = 150
            local bx = if dir < 0 then x - w else x
            plate(bx, y, w, 44, L.plate, 3)
            local n = s.score[name] or 0
            if c.score > 0 then
                local k = clamp(n / c.score, 0, 1) * w
                ui:box(if dir < 0 then x - k else x, y + 40, k, 4, { fill = with(col, 0.95), radius = 1 })
            end
            local v = if g.mode.once then g:alive_in(name) else n
            text(x + dir * 14, y + 8, `{v}`, 30, col, if dir < 0 then 1 else 0, { number = true })
            local team = g:team(name)
            text(x + dir * (w - 12), y + 14, team and team.title or p.name, 15, L.dim, if dir < 0 then 0 else 1)
            for i = 1, if c.rounds > 1 then c.rounds else 0 do
                local wx = x + dir * (10 + (i - 1) * 14)
                ui:ring(wx, y + 56, 4, if i <= (s.wins[name] or 0) then 4 else 1.4, 1, with(col, 0.9))
            end
        end
        if #c.teams == 2 then
            local own = if p.team ~= "" then p.team else c.teams[1].name
            side(own, -1)
            for _, x in c.teams do
                if x.name ~= own then side(x.name, 1) end
            end
        elseif #c.teams == 0 then
            side(g:side(p), -1)
            local best, n = nil, -1
            for _, q in g.players do
                local k = s.score[q.key] or 0
                if q ~= p and k > n then
                    best, n = q, k
                end
            end
            if best then side(best.key, 1) end
        end
    end

    -- Wer wen besiegt hat, oben rechts
    function B.kills(g, p)
        local y = 30
        for i = #B.feed, 1, -1 do
            local f = B.feed[i]
            local t = time.now - f.t
            if t > 6 or t < 0 then
                table.remove(B.feed, i)
                continue
            end
            local a = clamp(6 - t, 0, 1) * clamp(t / 0.12, 0, 1)
            local st = { style = style(L.style), size = 17 }
            local w1 = if f.by then ui:size(f.by, st) else 0
            local w2, w3 = ui:size(f.what, st), ui:size(f.who, st)
            local w = w1 + w2 + w3 + 48
            local x = ui.width - L.edge - w
            plate(x, y, w, 30, with(if f.mine then { 0.25, 0.05, 0.03, 0.72 } else L.plate, a), 3)
            if f.by then text(x + 12, y + 7, f.by, 17, with(f.by_color, a)) end
            text(x + w1 + 24, y + 7, f.what, 17, with(if f.head then { 1, 0.86, 0.45, 1 } else L.dim, a))
            text(x + w1 + w2 + 36, y + 7, f.who, 17, with(f.color, a))
            y += 35
        end
    end

    -- Große Worte: Aufwärmen, Start, Ergebnis, Auferstehen
    local WHY = {
        score = "Score reached", time = "Time is up", overtime = "Decided in overtime",
        eliminated = "Nobody left standing",
        defused = "Charge defused", exploded = "Charge detonated",
    }
    function B.words(g, p)
        local s = g.s
        local cx = ui.width / 2
        local function big(a, b, col)
            text(cx, 218, a, 60, col or L.ink, 0.5, { shadow = 0.9 })
            if b then text(cx, 288, b, 22, L.dim, 0.5) end
        end
        if s.phase == "warmup" then
            text(cx, 96, `Warm-up. The match begins in {math.ceil(s.clock)}`, 20, L.dim, 0.5)
        elseif s.phase == "freeze" then
            local how = if s.round > 1 or g.cfg.rounds > 1 then `Round {s.round}. {g.mode.hint}` else g.mode.hint
            big(`{math.max(1, math.ceil(s.clock))}`, how)
        elseif s.phase == "after" or s.phase == "over" then
            local mine = s.winner and s.winner == g:side(p)
            local team = s.winner and g:team(s.winner)
            local who = team and team.title or ""
            for _, q in g.players do
                if q.key == s.winner then who = q.name end
            end
            local head = if not s.winner then "Draw" elseif mine then "Victory" else "Defeat"
            if s.phase == "after" then head = if not s.winner then "Round drawn" else `{who} takes the round` end
            big(head, WHY[s.why] or s.why, if s.winner then g:color(s.winner) else L.ink)
        elseif not p.alive and p.back < 60 and not (g.eyes and g.eyes.film) then
            text(cx, 820, `Back in {math.max(1, math.ceil(p.back))}`, 24, L.ink, 0.5)
        end
        if s.overtime and s.phase == "live" then text(cx, 86, "Overtime. The next point wins", 20, L.bad, 0.5) end
        local n = B.note
        if n and time.now - n.t < 2.6 and s.phase == "live" then
            local a = clamp(2.6 - (time.now - n.t), 0, 1) * clamp((time.now - n.t) / 0.15, 0, 1)
            text(cx, 150, n.text, 28, with(n.color or L.ink, a), 0.5)
        end
        if g.eyes and g.eyes.label then
            text(cx, 900, g.eyes.label, 26, L.ink, 0.5)
            if g.eyes.sub then text(cx, 934, g.eyes.sub, 17, L.dim, 0.5) end
        end
    end

    -- Tafel aller Spieler, solange `scores` gehalten wird und nach dem Ende
    function B.table(g, p)
        local ok, held = pcall(input.down, input, "scores")
        if not (B.open or ok and held) and g.s.phase ~= "over" then return end
        local sides = if #g.cfg.teams > 0 then g:sides() else { "" }
        local w, row = 620, 34
        local x0 = ui.width / 2 - (w * #sides + 24 * (#sides - 1)) / 2
        local y0 = 360
        for i, side in sides do
            local x = x0 + (i - 1) * (w + 24)
            local list = {}
            for _, q in g.players do
                if side == "" or q.team == side then table.insert(list, q) end
            end
            table.sort(list, function(a, b)
                if a.points + a.kills ~= b.points + b.kills then return a.points + a.kills > b.points + b.kills end
                return a.n < b.n
            end)
            local col = if side ~= "" then g:color(side) else L.ink
            plate(x, y0, w, 58 + #list * row + 12, { 0.02, 0.025, 0.03, 0.74 }, 4)
            ui:box(x, y0, w, 3, { fill = with(col, 1), radius = 1 })
            local t = g:team(side)
            text(x + 18, y0 + 17, t and t.title or g.cfg.title, 24, col)
            local cols = { { "Kills", 330 }, { "Deaths", 400 }, { "Assists", 474 }, { "Damage", 548 } }
            table.insert(cols, { "Points", 606 })
            for _, c in cols do
                text(x + c[2], y0 + 26, c[1], 13, L.dim, 1)
            end
            for j, q in list do
                local y = y0 + 52 + (j - 1) * row
                if q == p then ui:box(x + 6, y, w - 12, row - 3, { fill = { 1, 1, 1, 0.09 }, radius = 2 }) end
                local c = if q.alive then L.ink else with(L.ink, 0.45)
                text(x + 18, y + 7, q.name, 18, c)
                for k, v in { q.kills, q.deaths, q.assists, math.floor(q.damage), q.points } do
                    text(x + cols[k][2], y + 7, `{v}`, 18, c, 1, { number = true })
                end
            end
        end
    end
end
