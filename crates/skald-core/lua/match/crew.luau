-- Wer auf welcher Seite spielt: Menschen gleichmäßig verteilen, ausgleichen, wenn welche gehen, und wer in die laufende
-- Partie zurückkehrt, findet Mannschaft und Zahlen wieder. Beschreibung in docs/en/matches.md#who-plays-where
local net = require("skald/net")
local shooter = require("skald/shooter")
local C = {}
-- Was in der Tafel steht
local SUMS = { "kills", "deaths", "assists", "damage", "points" }
-- So lange darf es ungleich sein, bevor jemand mitten in der Runde wechselt
local PATIENCE = 6
local kept, count, tilt = {}, 0, 0

function C.start()
    kept, count, tilt = {}, 0, 0
end
-- Menschen einer Mannschaft
local function people(g, team)
    local n = 0
    for _, q in g.players do
        if q.team == team and not q.bot then n += 1 end
    end
    return n
end
-- Seite für jemanden, der kommt: die mit den wenigsten Menschen, bei Gleichstand die mit den wenigsten überhaupt.
-- `wish`: dorthin, wenn sie dadurch nicht mehr werden als die anderen
function C.side(g, wish)
    local best, least, all
    for _, t in g.cfg.teams do
        local h, n = people(g, t.name), g:size(t.name)
        if t.name == wish then n = -1 end
        if not best or h < least or h == least and n < all then
            best, least, all = t.name, h, n
        end
    end
    return best
end

-- Kommen und gehen ----------------------------------------------------------
-- Jemand geht mitten in der Partie: merken, was er hatte
function C.keep(g, q)
    if q.bot or not q.login or not table.find({ "freeze", "live", "after" }, g.s.phase) then return end
    if not kept[q.login] then
        if count >= 128 then return end
        count += 1
    end
    local x = { team = q.team, loadout = q.loadout }
    for _, k in SUMS do
        x[k] = q[k]
    end
    if q.team == "" then x.score, x.wins = g.s.score[q.key], g.s.wins[q.key] end
    kept[q.login] = x
end
function C.known(name) return kept[name] end
-- Er ist wieder da
function C.back(g, q)
    local x = kept[q.login]
    if not x then return end
    kept[q.login] = nil
    count -= 1
    for _, k in SUMS do
        q[k] = x[k]
    end
    if q.team == "" and x.score then g.s.score[q.key], g.s.wins[q.key] = x.score, x.wins or 0 end
    emit("match:back", { p = q })
end

-- Wechseln ------------------------------------------------------------------
-- Falsch, wenn er bleibt: Er trägt etwas, oder die andere Mannschaft hat eine Figur für sich
function C.switch(g, p, team)
    local t, old = g:team(team), g:team(p.team)
    if not t or p.team == team then return false end
    if (t.character or "") ~= (old and old.character or "") then return false end
    if shooter.decides and p.s.carries then return false end
    local was, s = p.team, p.s
    p.team, p.seek = team, nil
    s.team, s.f.team = team, team
    if s.kit then s.kit.team = team end
    C.paint(g, p, old)
    require("skald/ai/gunner").notice(s)
    emit("match:team", { p = p, was = was, team = team })
    return true
end
-- Farben seiner Mannschaft. `old`: Wessen Farben er bisher trug, eine Mannschaft ohne eigene nimmt sie ihm ab
function C.paint(g, p, old)
    local t = g:team(p.team)
    if t and p.e.alive and (next(t.paint) or old and next(old.paint)) then p.e:paint(t.paint) end
end
-- Die größte und die kleinste Mannschaft, wenn zwischen beiden zwei Menschen oder mehr liegen
local function uneven(g)
    local from, to, most, least
    for _, t in g.cfg.teams do
        local n = people(g, t.name)
        if not most or n > most then
            from, most = t.name, n
        end
        if not least or n < least then
            to, least = t.name, n
        end
    end
    if not most or most - least < 2 then return nil end
    return from, to
end
-- Zuletzt gekommen, zuerst gewechselt. `down`: nur wer gerade am Boden liegt
local function mover(g, team, down)
    local best
    for _, q in g.players do
        if q.team ~= team or q.bot or q.s.carries or down and q.alive then continue end
        if not best or q.n > best.n then best = q end
    end
    return best
end
function C.even(g, down)
    for _ = 1, 32 do
        local from, to = uneven(g)
        local q = from and mover(g, from, down)
        if not q or not C.switch(g, q, to) then return end
        tilt = 0
    end
end
-- Nach Wertung: der Beste hierhin, die nächsten zwei dorthin, und so weiter
function C.share_out(g)
    local all, teams = {}, g.cfg.teams
    if #teams < 2 then return end
    for _, q in g.players do
        if not q.bot then table.insert(all, q) end
    end
    if #all < 4 then return end
    table.sort(all, function(a, b)
        local x, y = a.rating or 1000, b.rating or 1000
        return if x == y then a.n < b.n else x > y
    end)
    for i, q in all do
        local k, at = (i - 1) // #teams, (i - 1) % #teams
        C.switch(g, q, teams[if k % 2 == 0 then at + 1 else #teams - at].name)
    end
end

local mode = true
-- how: true = nach Köpfen, "rating" = vor jeder Partie auch nach Wertung, false = nie
function C.balance(how)
    if how ~= nil and type(how) ~= "boolean" and how ~= "rating" then
        error('online.new: balance is true, false or "rating"', 0)
    end
    mode = how ~= false and (how or true)
end
function C.step(g, dt)
    if not mode or g.s.phase ~= "live" or not net.online then
        tilt = 0
        return
    end
    tilt = if uneven(g) then tilt + dt else 0
    if tilt > PATIENCE then C.even(g, true) end
end
-- Kommt, bevor alle an ihren Plätzen aufstehen
on("match:phase", function(ev)
    local g = shooter.decides and require("skald/match").now
    if not g or not (ev.phase == "warmup" or ev.phase == "freeze") then return end
    local first = ev.phase == "warmup" or ev.round == 1 and ev.was ~= "warmup"
    if first then C.start() end
    if not mode or not net.online then return end
    if first and mode == "rating" then C.share_out(g) end
    C.even(g)
end)

return C
