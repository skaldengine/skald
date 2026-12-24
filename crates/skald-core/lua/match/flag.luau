-- Fahnen holen: die der anderen nach Hause tragen, die eigene bewachen.
local thing = require("skald/match/thing")
return function(modes)
    local F = { title = "Capture the flag", hint = "Bring their flag to yours", needs = "flag" }
    modes.flag = F
    function F.begin(g)
        g.s.mode.flags = {}
        for i, f in g.cfg.flag do
            g.s.mode.flags[i] = { team = f.team, state = "home", pos = f.pos, by = "", t = 0 }
        end
        for _, p in g.players do
            p.s.carries = nil
        end
    end
    local function show(g, i, f, who)
        local x = g.cfg.flag[i]
        thing(g, i, x.model, f.pos, who, { at = v3(0, -0.2, 0.2), rot = v3(0, 0, 12), paint = x.paint })
    end
    local function carrier(g, f)
        for _, p in g.players do
            if p.key == f.by then return p end
        end
        return nil
    end
    -- Beim Mitspieler, wo niemand `tick` rechnet
    function F.show(g)
        for _, p in g.players do
            p.s.carries = nil
        end
        for i, f in g.s.mode.flags or {} do
            local p = f.state == "carried" and carrier(g, f) or nil
            if p then p.s.carries = f.team end
            show(g, i, f, p)
        end
    end
    function F.tick(g, dt)
        for i, f in g.s.mode.flags do
            local home = g.cfg.flag[i].pos
            if f.state == "carried" then
                local p = carrier(g, f)
                if not p or not p.alive then
                    f.state, f.by, f.t = "lost", "", g.cfg.recall
                    if p then p.s.carries = nil end
                else
                    f.pos = p.e.pos
                    for j, own in g.s.mode.flags do
                        if own.team == p.team and own.state == "home" and dist(p.e.pos, g.cfg.flag[j].pos) < 1.6 then
                            f.state, f.pos, f.by, p.s.carries = "home", home, "", nil
                            p.points += 10
                            emit("match:flag", { team = f.team, p = p, what = "captured" })
                            g:award(p, 1, "flag")
                        end
                    end
                end
            else
                for _, p in g.players do
                    if not p.alive or not p.e.alive then continue end
                    local far = dist(p.e.pos, f.pos) > 1.3 or math.abs(p.e.pos.y - f.pos.y) > 1.6
                    if far then continue end
                    if p.team ~= f.team and not p.s.carries then
                        f.state, f.by, p.s.carries = "carried", p.key, f.team
                        emit("match:flag", { team = f.team, p = p, what = "taken" })
                        break
                    elseif p.team == f.team and f.state == "lost" then
                        f.state, f.pos = "home", home
                        p.points += 3
                        emit("match:flag", { team = f.team, p = p, what = "returned" })
                        break
                    end
                end
                if f.state == "lost" then
                    f.t -= dt
                    if f.t <= 0 then
                        f.state, f.pos = "home", home
                        emit("match:flag", { team = f.team, what = "returned" })
                    end
                end
            end
            show(g, i, f, if f.state == "carried" then carrier(g, f) else nil)
        end
    end
    function F.kill(g, p, by)
        if by and g:side(by) ~= g:side(p) then by.points += if p.s.carries then 3 else 1 end
    end
    function F.goal(g, p)
        local own, theirs, base
        local rank = g:rank(p)
        for i, f in g.s.mode.flags do
            if f.team == p.team then
                own, base = f, g.cfg.flag[i].pos
            else
                theirs = f
            end
        end
        if p.s.carries and base then
            -- Ohne die eigene Fahne zählt es nicht: Dann wartet er in der Nähe und wehrt sich
            if own.state ~= "home" then
                return { pos = base, radius = 5, why = "waits for the own flag", hold = true }
            end
            return { pos = base, radius = 0.8, exact = true, why = "brings the flag home", urgent = true, run = true }
        end
        if own and own.state == "lost" then
            return { pos = own.pos, radius = 0.6, why = "returns the flag", urgent = true }
        end
        -- Tragen beide Seiten eine Fahne, kommt keine nach Hause, bis einer der Träger fällt: Alle suchen den ihren
        local both = own and theirs and own.state == "carried" and theirs.state == "carried"
        if own and own.state == "carried" and (both or rank % 4 ~= 1) then
            return { pos = own.pos, radius = 2, why = "hunts the carrier", urgent = true }
        end
        if rank % 4 == 3 and own then return { pos = base, radius = 6, why = "guards the flag", hold = true } end
        if not theirs then return nil end
        if theirs.state == "carried" then return { pos = theirs.pos, radius = 4, why = "escorts the carrier" } end
        local close = dist(theirs.pos, p.e.pos) < 8
        return { pos = theirs.pos, radius = 0.6, why = "goes for the flag", urgent = close }
    end
    function F.marks(g, p)
        local out = {}
        for _, f in g.s.mode.flags or {} do
            table.insert(out, {
                pos = f.pos + v3(0, 2.1, 0), icon = "flag", side = f.team, k = 0, busy = f.state ~= "home",
                mine = p and f.by == p.key,
            })
        end
        return out
    end
end
