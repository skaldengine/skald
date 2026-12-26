-- scene: fight
-- time: 240
-- Bot for `skald test`: takes the sword without losing a potion, parries, dodges, strikes and wins the duel.
-- Fails when one of the events of skald/combat stays away, when the second blade does not arrive in the left hand,
-- or when the game is saved in the middle of the fight.
local combat = require("skald/combat")
local S, H = require("fight/stand"), require("fight/hero")
local hero, guard = S.hero, S.watchman
local t, worst, slow = 0, 0, false

local function toward(p, more)
    local i, d = more or {}, flat(p - hero.pos)
    if vector.magnitude(d) < 0.05 then return i end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    d = vector.normalize(d)
    i.x, i.y = vector.dot(d, vector.cross(ahead, UP)), vector.dot(d, ahead)
    return i
end
local function expect(ok, text)
    if not ok then fail(text) end
end
-- When a blow of the guard lands: seconds of its clip, counted from the start
local LANDS = { swing1 = 0.24, swing2 = 0.17, heavy = 0.62, cross = 0.48 }
local pressed = false
local function tap(key)
    pressed = not pressed
    return { [key] = pressed }
end

local function won()
    local n = S.n
    expect(S.phase == 2 and n.phase == 1, "the second phase never began")
    expect(S.twohanded, "the second blade never came")
    expect(dist(S.second.pos, guard:bone("hand_l")) < 0.4, "the second blade is not in the left hand")
    for _, what in { "hit", "hits", "parade", "dodged", "stagger", "lightning", "streak" } do
        expect((n[what] or 0) > 0, `the event "{what}" never came`)
    end
    expect(worst > 2, `the camera never tipped, most was {worst} degrees`)
    expect(math.abs(cam.roll) < 1, `the camera stays tipped by {cam.roll} degrees`)
    expect(slow, "no hit stop was felt")
    expect(n.saved == 1, `saved {n.saved or 0} times after the fight, expected 1`)
    pass(`won in {math.floor(t)} s: {n.hits} hits, {n.parade} parries, {n.dodged} dodges, {n.lightning} bolts`)
end

local since = 0
return function(dt)
    t += dt
    worst = math.max(worst, math.abs(cam.roll))
    slow = slow or time.scale == 1 and time.dt < time.real_dt * 0.3
    if store.duel == "won" then
        since += dt
        return if since > 3 then won() else {}
    end
    if store.duel == "lost" then fail(`the hero lost after {math.floor(t)} s, the guard had {combat.of(guard).hp}`) end
    if S.place == "silence" then
        if not H.armed and dist(hero.pos, S.stone.pos) > 1.2 then return toward(S.stone.pos) end
        return if H.f.state == "free" then tap("use") else {}
    end
    if S.place == "finish" then return {} end
    if t < 12 then expect(H.potions == 3, "taking the sword also drank a potion") end
    expect(not S.n.saved, "the game was saved in the middle of the fight")
    local f, g = combat.of(hero), combat.of(guard)
    local lands, at, d = LANDS[guard.clip], guard.clip_time, dist(hero.pos, guard.pos)
    if lands and g.state == "attack" and d < 3.6 and at < lands + 0.2 then
        -- The heavy blow is dodged, the others are parried
        if at > lands - 0.06 and f:ready() then return tap(if guard.clip == "heavy" then "dodge" else "block") end
        return {}
    end
    -- Out of the circle that warns
    if guard.clip == "call" then return toward(v3(hero.pos.z, 0, -hero.pos.x)) end
    if f.hp < 60 and H.potions > 0 and f:ready() then return tap("use") end
    if d > 1.9 then return toward(guard.pos) end
    return if g.state == "stagger" then tap("heavy") else tap("attack")
end
