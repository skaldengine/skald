-- Verstand eines Testspielers: Wen angreifen, wohin gehen, welche Waffe, wann nachladen, wann in Deckung.
local arms = require("skald/arms")
local aim = require("skald/ai/gunner/aim")
local cover = require("skald/ai/gunner/cover")
local legs = require("skald/ai/gunner/legs")
local wheels = require("skald/ai/gunner/ride")
local shooter = require("skald/shooter")
local W = {}

-- Entfernung, auf der eine Waffe am besten ist
local best_at = {}
local function best(w)
    if not best_at[w.name] then
        local d = 11
        if w.kind == "blade" then
            d = 1.1
        elseif w.kind == "shot" then
            d = 14
        elseif w.falloff[1] then
            d = clamp(w.falloff[1][1] * 0.85, 4, 30)
        end
        best_at[w.name] = d
    end
    return best_at[w.name]
end
-- Wie gut passt sie auf diese Entfernung? Sekunden bis zum Sieg, kleiner ist besser
local function worth(a, i, d)
    local w = arms.load(a.list[i])
    if w.kind == "none" then return math.huge end
    local need = 0
    if w.kind == "blade" then
        -- Hinlaufen kostet Zeit
        need = math.max(0, d - w.blade.reach) / 4.5
        d = math.min(d, w.blade.reach)
    elseif a.mags[i] <= 0 then
        if a.stock[i] == 0 then return math.huge end
        need = w.reload.empty
    end
    if w.kind == "shot" and w.shot.blast and d < w.shot.blast.radius * 1.4 then return 30 end
    local cone = math.tan(math.rad(lerp(w.spread.hip, w.spread.aim, 0.6))) * d
    local share = clamp(0.35 / math.max(cone, 0.05), 0.08, 0.75)
    local t = arms.kill_time(w, d, { share = share })
    return t + need + (if i == a.at then 0 else w.equip + 0.2)
end
local function choose(b, d)
    local a = b.s.arms
    -- Wer nur Fähigkeiten hat, hat nichts zu wählen
    if #a.list == 0 then return nil end
    if a.reload > 0 and a.mags[a.at] > 0 then return nil end
    local pick, score = a.at, worth(a, a.at, d) * (if a.mags[a.at] > 0 then 0.55 else 1)
    for i in a.list do
        local n = worth(a, i, d)
        if b.s.ride and arms.load(a.list[i]).kind == "blade" then continue end
        if n < score then
            pick, score = i, n
        end
    end
    return if pick ~= a.at then arms.load(a.list[pick]).slot else nil
end

-- In Ruhe gehört die Hauptwaffe in die Hand, solange es für sie noch etwas zu laden gibt
local function main(b)
    local a = b.s.arms
    if a.reload > 0 then return nil end
    for i, n in a.list do
        local w = arms.load(n)
        if w.kind ~= "blade" and w.kind ~= "none" and (a.mags[i] > 0 or a.stock[i] ~= 0) then
            return if i ~= a.at then w.slot else nil
        end
    end
    return nil
end

-- Wen er gerade am ehesten bekämpft: gesehen vor gehört, nah vor fern, angeschlagen vor frisch
local function enemy(b)
    local pick, score, know
    for _, k in b.e:known() do
        local t = shooter.of(k.who)
        if t and not t:dead() and (t.team == "" or t.team ~= b.s.team) and t ~= b.s then
            local n = dist(k.pos, b.e.pos) * 0.05 + (t.f.hp / t.f.max_hp) * 0.5
            if not k.seen then n += 2 + k.since * 0.5 end
            if t == b.foe then n -= 0.6 end
            if t.carries then n -= 1 end
            if t.s.shield > 0 then n += 1.5 end
            if not score or n < score then
                pick, score, know = t, n, k
            end
        end
    end
    return pick, know
end

-- Auf den Weg zum Ziel, falsch wenn er schon da ist
local function to_goal(b)
    local r, d = b.goal.radius or 1.2, dist(b.goal.pos, b.e.pos)
    if d <= r and not (b.goal.exact and d > 0.6) then return false end
    legs.go(b, b.goal.pos, { near = math.min(r * 0.7, 1.2) })
    return true
end

function W.think(b, M)
    local s, a, l = b.s, b.s.arms, b.l
    local foe, k = enemy(b)
    local saw = b.sees
    b.sees = foe ~= nil and k.seen and k.aware >= 0.5
    if foe ~= b.foe and b.sees or (b.sees and not saw and b.calm > 0.8) then aim.meet(b) end
    b.foe, b.know = foe, k
    local w = arms.now(a)
    b.best = if w then best(w) else 10
    local hurt = s.f.hp / s.f.max_hp
    b.switch = nil
    b.goal = M.goal and M.goal(b) or nil
    local d = foe and dist(foe.e.pos, b.e.pos) or 99
    if foe and b.sees then
        b.watch = nil
        if time.now - b.pick > 0.7 then
            b.pick = time.now
            b.switch = choose(b, d)
        end
        if s.ride then return wheels.think(b) end
        -- Wer nur noch heim will, verlässt dafür auch seine Deckung
        if b.goal and b.goal.run and to_goal(b) then
            b.mode, b.why = "goal", b.goal.why
            return
        end
        -- Leer oder angeschlagen: weg aus der Sicht, wenn er vorsichtig ist
        local weak = hurt < 0.35 or (a.reload > 0.5 and d > 5)
        if b.mode == "hide" and not legs.there(b) then
            b.why = "running for cover"
            return
        end
        if weak and not b.bolts and rand() < l.care then
            if cover.hide(b) then
                b.mode, b.why = "hide", if hurt < 0.35 then "hurt" else "reloading"
                return
            end
        end
        if b.mode == "cover" and cover.holds(b) then return end
        if w and w.kind == "blade" and not b.bolts and d > w.blade.reach * 0.8 then
            b.mode, b.why = "rush", "blade in the hand"
            legs.go(b, foe.e.pos, { near = 0.9 })
            return
        end
        -- Ein dringendes Ziel geht vor: Er schießt im Laufen
        if b.goal and b.goal.urgent and to_goal(b) then
            b.mode, b.why = "goal", b.goal.why
            return
        end
        if cover.take(b, w, d) then
            b.mode, b.why = "cover", `fights {foe.name} from cover`
            return
        end
        b.mode, b.why = "fight", `sees {foe.name}`
        return
    end
    -- Wer im Gefecht zur Pistole griff, nimmt danach wieder die Hauptwaffe und lädt sie
    if b.calm > 1 then b.switch = main(b) end
    if s.ride then return wheels.think(b) end
    if b.goal and b.goal.run and (b.mode == "cover" or b.mode == "hide") then b.mode = "goal" end
    -- Aus der Deckung sieht er seinen Gegner nur, wenn er herausschaut
    if b.mode == "cover" and cover.holds(b) then return end
    if b.mode == "hide" and not legs.there(b) then return end
    if b.mode == "hide" and (a.reload > 0 or b.calm < 1.2) then return end
    -- Zuletzt gesehen: nachsehen, wenn es nicht vom Ziel ablenkt
    if foe and k.since < 5 and not s.carries and (not b.goal or not b.goal.urgent) and hurt > 0.3 then
        b.mode, b.why = "hunt", `looks for {foe.name}`
        b.watch = k.pos + v3(0, 1.3, 0)
        if not b.goal or not b.goal.hold or dist(k.pos, b.goal.pos) < 14 then
            legs.go(b, k.pos, { run = k.since > 1.5 })
            return
        end
    end
    b.watch = if foe and k.since < 3 then k.pos + v3(0, 1.3, 0) else nil
    if wheels.board(b) then return end
    if b.goal then
        b.mode, b.why = "goal", b.goal.why or "objective"
        local r = b.goal.radius or 1.2
        if to_goal(b) then
            return
        elseif b.goal.use then
            legs.halt(b)
        elseif legs.there(b) and nav.ready and rand() < 0.12 then
            -- Beim Bewachen nicht stehen wie eine Säule
            local p = nav:random(b.goal.pos, r)
            if p then legs.go(b, p, { run = false }) end
        end
        return
    end
    b.mode, b.why = "roam", "nobody around"
    if legs.there(b) then
        local p = nav.ready and nav:random(b.e.pos, 30)
        if p then legs.go(b, p) end
    end
end

-- Fähigkeiten: Wozu eine gut ist, verrät die Art ihres ersten Effekts
local function trick(b, c)
    local s = b.s
    b.trick = rand(0.7, 1.8)
    if rand() > b.l.tricks then return end
    local d = b.foe and dist(b.foe.e.pos, b.e.pos) or 99
    local hurt = s.f.hp / s.f.max_hp
    for _, n in s.kit.abilities or {} do
        local k = shooter.ability.load(n)
        local f = k.effect[1]
        local good = false
        if not f or not s.u:can(n) then
            good = false
        elseif k.bot then
            good = k.bot(b, d, hurt)
        elseif f.kind == "heal" then
            good = hurt < 0.6
        elseif f.kind == "dash" or f.kind == "blink" then
            good = time.now - (b.hit or -9) < 0.6 or (b.mode == "goal" and b.goal and b.goal.urgent)
        elseif f.kind == "shot" or f.kind == "damage" then
            good = b.sees and d > 7 and d < 24 and b.error < 8
        elseif f.kind == "buff" then
            good = b.sees and d < 25 and hurt < 0.85
        elseif f.kind == "zone" then
            good = (b.goal ~= nil and dist(b.goal.pos, b.e.pos) < 6) or (b.sees and hurt < 0.7)
        end
        if good then
            c.ability = n
            return
        end
    end
end

-- Abzug, Magazin, Tasten
function W.act(b, c, dt)
    local s, a = b.s, b.s.arms
    local w = arms.now(a)
    if b.switch then
        c.slot, b.switch = b.switch, nil
        return
    end
    b.trick -= dt
    if b.trick <= 0 then trick(b, c) end
    if b.goal and b.goal.use and not b.sees and dist(b.goal.pos, b.e.pos) < (b.goal.radius or 1.2) then
        c.use, c.x, c.y, c.crouch = true, 0, 0, true
    end
    if not w or b.bolts then return end
    local far = b.far or 10
    c.aim = b.sees and b.wait <= 0 and w.kind == "ray" and far > (if w.pellets > 1 then 9 else 6)
    b.pause = math.max(0, (b.pause or 0) - dt)
    if b.sees and b.wait <= 0 then
        local ok
        if w.kind == "blade" then
            ok = far < w.blade.reach + 0.35 and b.error < 30
        else
            -- Schrot streut zwar weit, voll trifft es nur, wenn die Mitte sitzt
            local cone = shooter.arms.spread(a) * (if w.pellets > 1 then 0.1 else 0.6)
            ok = b.error < (b.size + cone) * b.l.slack + 0.4 and far < w.range
            -- Ein einzelner Schuss will ruhig stehen: Er hält an und wartet, bis die Waffe steht
            if w.mode == "single" and w.pellets == 1 and far > 5 and w.spread.move > 1.5 then
                if b.pause < 0.3 then c.x, c.y = 0, 0 end
                ok = ok and cone < b.size * 1.2
            end
            if w.kind == "shot" and w.shot.blast then ok = b.error < 4 and far > w.shot.blast.radius * 1.2 end
        end
        if ok and b.pause <= 0 then
            if w.mode == "auto" then
                c.fire = true
                -- Auf Entfernung in kurzen Stößen
                b.series = (b.series or 0) + dt
                local most = if far > 26 then 0.28 elseif far > 14 then 0.55 else 2
                if b.series > most * (1.5 - b.l.recoil * 0.5) then
                    b.series, b.pause = 0, rand(0.16, 0.34)
                end
            else
                -- Einzeln: drücken, loslassen
                c.fire = not a.held
                if c.fire then b.pause = 60 / w.rate * rand(0.95, 1.25) + (1 - b.l.recoil) * 0.08 end
            end
        else
            b.series = math.max(0, (b.series or 0) - dt)
        end
    elseif w.magazine > 0 and a.reload <= 0 then
        local share = a.mags[a.at] / w.magazine
        if share < 0.35 and b.calm > 0.8 or share < 0.8 and b.calm > 4 then c.reload = true end
    end
    if b.sees and w.magazine > 0 and a.mags[a.at] < w.cost then c.fire = not a.held end
end

return W
