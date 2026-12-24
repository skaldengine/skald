-- Anzeige vor und nach der Partie: Vorraum mit Karten und Bereitschaft, Ehrentafel.
return function(B, tools)
    local L, text, plate, with = B.look, B.text, tools.plate, B.with
    local GOLD = { { 1, 0.82, 0.38, 1 }, { 0.82, 0.86, 0.90, 1 }, { 0.86, 0.58, 0.36, 1 } }
    local DARK = { 0.02, 0.025, 0.03, 0.78 }

    -- Karten nebeneinander, mit den Stimmen
    local function maps(l, p, y)
        local n = #l.maps
        if n < 2 then return y end
        local w = math.min(270, (B.w - 80) / n - 16)
        local count, most = {}, 0
        for _, i in l.votes do
            count[i] = (count[i] or 0) + 1
            most = math.max(most, count[i])
        end
        local x = B.w / 2 - (n * (w + 16) - 16) / 2
        for i, m in l.maps do
            local own, k = l.votes[p.key] == i, count[i] or 0
            local first = if most > 0 then k == most else i == l.next
            plate(x, y, w, 96, DARK, 4)
            if own then ui:box(x, y, w, 96, { fill = { 1, 1, 1, 0.08 }, radius = 4, edge = 2, line = L.ink }) end
            if first then ui:box(x, y + 92, w, 4, { fill = L.good, radius = 1 }) end
            text(x + 16, y + 16, m.title, 23, if own or first then L.ink else with(L.ink, 0.75))
            text(x + 16, y + 52, m.note, 15, L.dim)
            if k > 0 then text(x + w - 16, y + 50, `{k}`, 26, if first then L.good else L.ink, 1, { number = true }) end
            x += w + 16
        end
        return y + 96 + 26
    end
    -- Eine Spalte: Kopf, dann einer je Zeile
    local function column(l, x, y, w, title, color, all, machines)
        plate(x, y, w, 52 + (#all + (if machines > 0 then 1 else 0)) * 34 + 8, DARK, 4)
        ui:box(x, y, w, 3, { fill = color, radius = 1 })
        text(x + 16, y + 14, title, 22, color)
        y += 50
        for _, q in all do
            local ok = l.ready[q.key]
            ui:ring(x + 24, y + 15, 7, if ok then 7 else 1.6, 1, if ok then L.good else L.dim)
            text(x + 44, y + 6, q.name, 18, if ok then L.ink else with(L.ink, 0.7))
            local note = ""
            if q.net and not q.net.here then
                note = "is loading"
            elseif q.net and q.net.ping > 0 then
                note = `{math.floor(q.net.ping)} ms`
            end
            text(x + w - 16, y + 9, note, 14, L.dim, 1)
            y += 34
        end
        if machines > 0 then
            text(x + 44, y + 7, if machines == 1 then "1 bot" else `{machines} bots`, 16, L.dim)
        end
    end
    function B.lobby(g, p)
        local s, l = g.s, g.s.lobby
        if s.phase ~= "lobby" or not l then return end
        local person = require("skald/match/lobby").person
        ui:box(0, 0, B.w, B.h, { fill = { 0.01, 0.012, 0.015, 0.5 } })
        local cx = B.w / 2
        text(cx, 64, "Waiting room", 44, L.ink, 0.5, { shadow = 1 })
        local n, ready = 0, 0
        for _, q in g.players do
            if person(q) then n += 1 end
            if l.ready[q.key] then ready += 1 end
        end
        local line = if not l.runs
            then (if n < l.least then `{n} of {l.least} players are here` else "Waiting until most are ready")
            else `{ready} of {n} ready. The match begins in {tools.clock(s.clock)}`
        text(cx, 124, line, 21, if l.runs then L.good else L.dim, 0.5)
        -- Den Vorraum gibt es nur mit skald/net
        local room = require("skald/net").room
        if room then text(cx, 153, `Others join with the code {room}`, 18, L.ink, 0.5) end
        local y = maps(l, p, if room then 188 else 176)
        -- Je Mannschaft eine Spalte, ohne Mannschaften so viele wie nötig
        local rows = {}
        if #g.cfg.teams > 0 then
            for _, t in g.cfg.teams do
                local color = with(g:color(t.name), 1)
                table.insert(rows, { title = t.title, color = color, side = t.name, all = {}, machines = 0 })
            end
        else
            for i = 1, clamp(math.ceil(n / 12), 1, 4) do
                table.insert(rows, { title = if i == 1 then "Players" else "", color = L.ink, all = {}, machines = 0 })
            end
        end
        local at, most = 0, 1
        for _, q in g.players do
            local r = rows[1]
            if #g.cfg.teams > 0 then
                for _, x in rows do
                    if x.side == q.team then r = x end
                end
            elseif person(q) then
                r = rows[at % #rows + 1]
                at += 1
            end
            if person(q) then table.insert(r.all, q) else r.machines += 1 end
            most = math.max(most, #r.all + 1)
        end
        local w = math.min(400, (B.w - 80) / #rows - 20)
        -- Was nicht ins Bild passt, wird kleiner
        local k = math.min(1, (B.h - y - 110) / (most * 34 + 60))
        ui:push({ x = cx, y = y, scale = k, pivot = { 0, 0 } })
        local x = -(#rows * (w + 20) - 20) / 2
        for _, r in rows do
            column(l, x, 0, w, r.title, r.color, r.all, r.machines)
            x += w + 20
        end
        ui:pop()
        if g.viewer then return end
        local enter = ui:key(require("skald/shooter/keys").name("ready"))
        local keys = `{enter}  {if l.ready[p.key] then "not ready yet" else "ready"}`
        if #l.maps > 1 then keys ..= `      {ui:key("menu_left")} {ui:key("menu_right")}  vote` end
        B.line(cx, B.h - 66, keys, 20)
    end

    -- Aufschrift einer Auszeichnung und ihr Wert
    local WORDS = {
        kills = { "Most takedowns", "%d" }, goal = { "For the objective", "%d points" },
        damage = { "Most damage", "%d" }, run = { "Longest streak", "%d in a row" },
        heads = { "Sharpest eye", "%d to the head" }, far = { "Longest shot", "%d m" },
        assists = { "Best helper", "%d assists" },
    }
    function B.honour(what, n)
        local w = WORDS[what] or { what, "%d" }
        return w[1], string.format(w[2], n)
    end
    local function find(g, key)
        for _, q in g.players do
            if q.key == key then return q end
        end
        return nil
    end
    -- So viel Platz braucht sie unten im Bild
    function B.hall_room(g) return if g.s.phase == "over" and g.s.honours then 186 else 0 end
    function B.honours(g, p)
        local h = g.s.honours
        if g.s.phase ~= "over" or not h or p.eyes and p.eyes.film then return end
        -- Eine nach der anderen
        B.hall_since = B.hall_since or time.now
        local age = time.now - B.hall_since
        local function row(y, all, w, high)
            local x = B.w / 2 - (#all * (w + 12) - 12) / 2
            for i, c in all do
                local a = smooth(clamp((age - i * 0.12) / 0.3, 0, 1))
                plate(x, y, w, high, with(DARK, a), 4)
                ui:box(x, y, 4, high, { fill = with(c.color, a), radius = 1 })
                text(x + 18, y + 9, c.head, 14, with(L.dim, a))
                text(x + 18, y + 29, c.name, if high > 70 then 23 else 18, with(c.color, a))
                text(x + w - 14, y + high - 25, c.value, 15, with(L.ink, a * 0.85), 1)
                x += w + 12
            end
        end
        local best, rest = {}, {}
        for i, key in h.top do
            local q = find(g, key)
            if not q then continue end
            table.insert(best, {
                head = if i == 1 then "Player of the match" else `{i}`, name = q.name, color = GOLD[i],
                value = `{q.kills} : {q.deaths}`,
            })
        end
        for _, x in h.list do
            local q = find(g, x.key)
            if not q then continue end
            local head, value = B.honour(x.what, x.n)
            table.insert(rest, { head = head, name = q.name, color = with(g:color(g:side(q)), 1), value = value })
        end
        row(B.h - 178, best, math.min(320, (B.w - 60) / 3 - 12), 76)
        row(B.h - 92, rest, math.min(250, (B.w - 60) / 5 - 12), 64)
    end
    on("match:phase", function() B.hall_since = nil end)
end
