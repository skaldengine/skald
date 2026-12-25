-- scene: pvp
-- time: 90
-- The waiting room: vote for the second match with the keys, get ready, play it, see who gets an honour at the end, and
-- back into the waiting room. On the way one bot changes its team.
local match = require("skald/match")
local online = require("skald/match/online")
local lobby = require("skald/match/lobby")
local wire = require("skald/match/wire")
local beat, step, since = 0, "open", 0
local function to(name)
    step, since = name, 0
end
return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    beat += 1
    since += dt
    if since > 40 then fail(`40 seconds in step "{step}", the match says "{g.phase}"`) end
    local s, l, me = g.s, g.s.lobby, g.me
    if step == "open" and beat > 3 then
        online.opts.lobby = { secs = 5, all = 1 }
        lobby.setup(g, online.opts.lobby, online.list, online.play)
        lobby.open(1)
        to("vote")
    elseif step == "vote" then
        if g.phase ~= "lobby" or not me.s.held then fail("nobody waits in the waiting room") end
        if #l.maps ~= #online.list then fail(`{#l.maps} matches to choose from`) end
        if #wire.unpack(wire.pack(l)).maps ~= #l.maps then fail("others would see another waiting room") end
        if l.votes[me.key] == 2 then
            to("ready")
        else
            return { menu_right = beat % 6 < 3 }
        end
    elseif step == "ready" then
        if not l then
            to("play")
        elseif since > 0.5 and not l.ready[me.key] then
            return { menu_ok = beat % 6 < 3 }
        elseif l.ready[me.key] and s.clock > 1.1 then
            fail(`everybody is ready and it still takes {s.clock} s`)
        end
    elseif step == "play" then
        if g.cfg.name ~= online.list[2] then fail(`{g.cfg.name} is played, not what was chosen`) end
        if g.phase == "warmup" and me.s.held then fail("still held after the waiting room") end
        if g.phase == "live" and not g.changed then
            g.changed = true
            for _, p in g.players do
                if p.bot and p.team ~= me.team and not p.s.carries then
                    if not g:switch(p, me.team) or p.s.team ~= me.team then fail(`{p.name} keeps the team`) end
                    break
                end
            end
            me.kills, me.points, me.damage = 7, 3, 900
            while s.phase == "live" and s.round < 9 do
                s.wins[me.team] = g.cfg.rounds
                g:win(me.team, "score")
            end
            if s.phase ~= "over" then fail(`the match is won and says "{s.phase}"`) end
            to("over")
        end
    elseif step == "over" then
        local h = s.honours
        if g.phase == "over" then
            if not h or h.top[1] ~= me.key or #h.list == 0 then fail("the best player gets no honour") end
        elseif g.phase == "lobby" then
            if h then fail("the honours of the last match are still there") end
            pass(`waiting room, {g.cfg.name}, honours, waiting room`)
            return {}
        end
    end
    return {}
end
