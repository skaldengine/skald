-- Anzeige der Partie: Punkte, Uhr, Liste der Besiegten, große Worte, Tafel der Spieler.
return function(B, tools)
    local L, text, plate, with, style = B.look, B.text, tools.plate, B.with, tools.style
    local clock = tools.clock
    -- Punkte und Uhr oben in der Mitte
    function B.score(g, p)
        local cx, y = B.w / 2, 26
        local s, c = g.s, g.cfg
        local up = s.phase == "live" and c.time <= 0
        local t = if up and not s.mode.standing then "" elseif s.overtime then "+" else clock(s.clock)
        plate(cx - 52, y, 104, 44, L.plate, 3)
        local late = s.clock < 10 and s.phase == "live" and not up
        text(cx, y + 11, t, 24, if late then L.bad else L.ink, 0.5, { number = true })
        if s.mode.standing then return B.standing(g, p, cx, y) end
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
            local x = B.w - L.edge - w
            local mine = f.p == p or f.from == p
            plate(x, y, w, 30, with(if mine then { 0.25, 0.05, 0.03, 0.82 } else { 0.02, 0.025, 0.03, 0.72 }, a), 3)
            if f.by then text(x + 12, y + 7, f.by, 17, with(f.by_color, a)) end
            local what = if f.head then { 1, 0.86, 0.45, 1 } else with(L.ink, 0.8)
            text(x + w1 + 24, y + 7, f.what, 17, with(what, a))
            text(x + w1 + w2 + 36, y + 7, f.who, 17, with(f.color, a))
            y += 35
        end
    end

    -- Große Worte: Aufwärmen, Start, Ergebnis, Auferstehen
    local WHY = {
        score = "Score reached", time = "Time is up", overtime = "Decided in overtime",
        eliminated = "Nobody left standing", last = "The last one standing",
        defused = "Charge defused", exploded = "Charge detonated",
    }
    -- Eine Zeile auf dunklem Grund, damit sie auch vor hellem Himmel zu lesen ist. y ist die obere Kante der Schrift
    function B.line(cx, y, t, size, color, a)
        a = a or 1
        local w = ui:size(t, { style = style(L.style), size = size })
        plate(cx - w / 2 - 14, y - 7, w + 28, size + 14, { 0.02, 0.025, 0.03, 0.62 * a }, 3)
        text(cx, y, t, size, with(color or L.ink, a), 0.5)
    end
    function B.words(g, p)
        local s = g.s
        local cx, high = B.w / 2, B.h * 0.2
        local function big(a, b, col)
            text(cx, high, a, 60, col or L.ink, 0.5, { shadow = 1 })
            if b then B.line(cx, high + 76, b, 22) end
        end
        if s.phase == "warmup" then
            B.line(cx, 96, `Warm-up. The match begins in {math.ceil(s.clock)}`, 20)
        elseif s.phase == "freeze" then
            local how = if s.round > 1 or g.cfg.rounds > 1 then `Round {s.round}. {g.mode.hint}` else g.mode.hint
            big(`{math.max(1, math.ceil(s.clock))}`, how)
        elseif s.phase == "after" or s.phase == "over" then
            local mine = s.winner and s.winner == g:side(p)
            local team = s.winner and g:team(s.winner)
            local who = team and team.title or "Somebody who left"
            for _, q in g.players do
                if q.key == s.winner then who = q.name end
            end
            local head = if not s.winner then "Draw" elseif mine then "Victory" else "Defeat"
            if s.phase == "over" and s.winner and g.viewer then head = `{who} wins` end
            if s.phase == "after" then head = if not s.winner then "Round drawn" else `{who} takes the round` end
            local why = WHY[s.why] or s.why
            local place = g.mode.placed and g.mode.placed(g, g:side(p))
            if place and place > 1 then why = `Place {place} of {s.mode.of}. {who} won` end
            big(head, why, if s.winner then g:color(s.winner) else L.ink)
        elseif not p.alive and p.player and p.back < 60 and not (p.eyes and p.eyes.film) then
            B.line(cx, B.h - 260, `Back in {math.max(1, math.ceil(p.back))}`, 24)
        end
        if s.overtime and s.phase == "live" then B.line(cx, 90, "Overtime. The next point wins", 20, L.bad) end
        local n = B.mind(p).note
        if n and time.now - n.t < 2.6 and (s.phase == "live" or s.phase == "freeze") then
            local a = clamp(2.6 - (time.now - n.t), 0, 1) * clamp((time.now - n.t) / 0.15, 0, 1)
            B.line(cx, 150, n.text, 28, n.color, a)
        end
        B.caption(p.eyes)
    end

    -- Tafel aller Spieler, solange `scores` gehalten wird und nach dem Ende
    function B.table(g, p)
        local i = p.s.seat and p.s.seat.input or input
        local ok, held = pcall(i.down, i, "scores")
        if not (B.open or ok and held) and (g.s.phase ~= "over" or p.eyes and p.eyes.film) then return end
        local sides = if #g.cfg.teams > 0 then g:sides() else { "" }
        -- Mit Rangliste eine Spalte mehr
        local rated = false
        for _, q in g.players do
            rated = rated or q.rating ~= nil
        end
        local w, row = if rated then 734 else 620, 34
        -- Ohne Mannschaften bei vielen Leuten zwei Spalten, die Besten links
        local wide = #g.cfg.teams == 0 and #g.players > 20
        local rows = if wide then math.ceil(#g.players / 2) else math.huge
        if wide then sides = { "", "" } end
        local all, most = w * #sides + 24 * (#sides - 1), 0
        for _, side in sides do
            most = math.max(most, if side == "" then math.min(#g.players, rows) else g:size(side))
        end
        -- Was nicht ins Bild passt, wird kleiner. Am Ende steht darunter die Ehrentafel
        local room = B.hall_room(g)
        local k = math.min(1, (B.w - 30) / all, (B.h - 150 - room) / (most * row + 70))
        local x0, y0 = -all / 2, 0
        local top = math.max(120, math.min(B.h / 3, B.h - 30 - room - (most * row + 70) * k))
        ui:push({ x = B.w / 2, y = top, scale = k })
        for i, side in sides do
            local x = x0 + (i - 1) * (w + 24)
            local list = {}
            for _, q in g.players do
                if side == "" or q.team == side then table.insert(list, q) end
            end
            table.sort(list, function(a, b)
                -- Wer länger stand, steht weiter oben
                if g.mode.placed then
                    local x, y = g.mode.placed(g, g:side(a)) or 0, g.mode.placed(g, g:side(b)) or 0
                    if x ~= y then return x < y end
                end
                if a.points + a.kills ~= b.points + b.kills then return a.points + a.kills > b.points + b.kills end
                return a.n < b.n
            end)
            if rows < math.huge then list = table.move(list, (i - 1) * rows + 1, math.min(i * rows, #list), 1, {}) end
            local col = if side ~= "" then g:color(side) else L.ink
            plate(x, y0, w, 58 + #list * row + 12, { 0.02, 0.025, 0.03, 0.74 }, 4)
            ui:box(x, y0, w, 3, { fill = with(col, 1), radius = 1 })
            local t = g:team(side)
            text(x + 18, y0 + 17, t and t.title or g.cfg.title, 24, col)
            local cols = { { "Kills", 330 }, { "Deaths", 400 }, { "Assists", 474 }, { "Damage", 548 } }
            table.insert(cols, { "Points", 606 })
            if rated then text(x + 680, y0 + 26, "Rating", 13, L.dim, 1) end
            for _, c in cols do
                text(x + c[2], y0 + 26, c[1], 13, L.dim, 1)
            end
            for j, q in list do
                local y = y0 + 52 + (j - 1) * row
                if q == p then ui:box(x + 6, y, w - 12, row - 3, { fill = { 1, 1, 1, 0.09 }, radius = 2 }) end
                local c = if q.alive then L.ink else with(L.ink, 0.45)
                text(x + 18, y + 7, q.name, 18, c)
                -- Seine Leitung ist weg, sein Platz wartet eine Weile auf ihn
                if q.net and not (q.bot or q.machine) and not q.net.here then
                    local w0 = ui:size(q.name, { style = style(L.style), size = 18 })
                    text(x + 26 + w0, y + 11, "cut off", 13, L.bad)
                end
                for k, v in { q.kills, q.deaths, q.assists, math.floor(q.damage), q.points } do
                    text(x + cols[k][2], y + 7, `{v}`, 18, c, 1, { number = true })
                end
                if q.rating then text(x + 680, y + 7, `{q.rating}`, 18, c, 1, { number = true }) end
                local gain = q.gain or 0
                if gain ~= 0 then
                    local sign, col2 = if gain > 0 then "+" else "", if gain > 0 then L.good else L.bad
                    text(x + 724, y + 10, `{sign}{gain}`, 14, col2, 1, { number = true })
                end
            end
        end
        ui:pop()
    end
end
