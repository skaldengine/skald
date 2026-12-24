-- Was Gegner voneinander wissen dürfen. Wen jemand sieht, findet die Engine heraus (`sight = true` in net.toml), was
-- er hört, steht hier: Schüsse, Schritte, Fähigkeiten, Fahrzeuge. Alle anderen Gegner schickt der Server ihm nicht.
-- Wie weit etwas zu hören ist, steht unter [hear] in der Partie, beschrieben in docs/en/matches.md#what-a-player-knows
local net = require("skald/net")
local shooter = require("skald/shooter")
local V = {}
local BEAT = 0.25 -- so oft wird nach Schritten gesehen
local game, wait = nil, 0
local seen -- so weit sieht man in dieser Partie, wie der Server es zuletzt hörte

local function active() return game ~= nil and net.server and net.online end
function V.start(g)
    game, wait, seen = g, 0, nil
end
-- Vor und nach einer Partie, und wo sie es so will, ist nichts geheim
local function everybody_knows()
    local phase = game.s.phase
    return not game.cfg.hidden or phase == "wait" or phase == "lobby" or phase == "over"
end
local function loud(s)
    local h = game.cfg.hear
    if s.ride then return if math.abs(s.ride.car.speed) > 1 then h.ride else 0 end
    if s.s.duck > 0.5 or vector.magnitude(flat(s.e.vel)) < 2.2 then return 0 end
    return if s.s.runs then h.step * 1.4 else h.step
end
-- Nach jedem Schritt des Servers
function V.step(dt)
    wait -= dt
    if wait > 0 or not active() then return end
    wait = BEAT
    if seen ~= game.cfg.see then
        seen = game.cfg.see
        net.see(if seen > 0 then seen else nil)
    end
    local open = everybody_knows()
    for _, p in net.players do
        if p.sees_all ~= open then p.sees_all = open end
    end
    if open then return end
    for _, q in game.players do
        local far = if q.alive and q.e.alive then loud(q.s) else 0
        if far > 0 then net.reveal(q.e, BEAT * 2, far) end
    end
end
function V.shot(s, weapon)
    if not active() then return end
    local w, h = shooter.arms.load(weapon), game.cfg.hear
    net.reveal(s.e, 1.2, if w.kind == "blade" then h.step else w.noise * h.shot)
end
-- Was fliegt oder liegen bleibt, muss jeder sehen können, also erfahren auch alle, woher es kam
function V.trick(s, ability)
    if not active() then return end
    net.reveal(s.e, 1.2, if ability.target == "self" then game.cfg.hear.ability else nil)
end
-- Wo jemand fiel, sieht jeder, und er selbst, wer es war. Zurück ist er wieder für alle fort
function V.down(q, by)
    if not active() then return end
    net.reveal(q.e, clamp(q.back - 0.3, 0.3, 2.5))
    if by and by ~= q and by.e.alive and q.net and not q.net.bot then net.reveal(by.e, clamp(q.back, 0.5, 3), q.net) end
end
function V.back(q)
    if not active() then return end
    net.reveal(q.e, 0)
    if q.net and q.net.watching then q.net.watching = nil end
end
-- Wer gefallen ist, sieht durch die Augen eines anderen: eines Mitspielers, ohne Mannschaften irgendeines, wenn er
-- nicht mehr zurückkommt. Er erfährt dann genau, was der erfährt
function V.watch(q, whom)
    if not q or not q.net then return end
    q.net.watching = if whom and not q.alive and V.may(game, q, whom) then whom.e else nil
end
-- Wem darf zusehen, wer ausgeschieden ist? Den eigenen Leuten. Steht von denen niemand mehr und kommt keiner zurück,
-- kann er niemandem mehr etwas verraten, und dann allen
function V.may(g, q, whom)
    if whom == q or not whom.alive then return false end
    if q.team ~= "" and whom.team == q.team then return true end
    return q.back == math.huge and (q.team == "" or g:alive_in(q.team) == 0)
end
-- Stand der Spielart, ohne was diese Mannschaft nicht wissen darf
function V.mode(team)
    local s, hide = game.s.mode, game.mode.secret
    return if hide and not everybody_knows() then hide(game, team) else s
end

return V
