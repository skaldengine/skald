-- scene: start
-- time: 120
-- Bot for `skald test`: solves every level with the solution that stands in levels.toml. A solution that no longer
-- works, a level that cannot be reached, or an undo that brings back something else makes it fail.
local LEVELS = data("levels").level
local KEYS = { R = { x = 1 }, L = { x = -1 }, U = { y = 1 }, D = { y = -1 } }
local hero = world:find("hero")
local n, i, rest, solved, since = 1, 0, 0.5, false, 0
local undo = nil
store.level = 1

on("solved", function(ev)
    if ev.name ~= LEVELS[n].name then fail(`solved '{ev.name}' while playing '{LEVELS[n].name}'`) end
    solved = true
end)

return function(dt)
    since += dt
    if since > 40 then fail(`level '{LEVELS[n].name}' is not solved by its way`) end
    rest -= dt
    if rest > 0 then return {} end
    if solved then
        if n == #LEVELS then pass(`all {n} levels solved`) end
        n, i, rest, solved, since = n + 1, 0, 2.8, false, 0
        return {}
    end
    local way = LEVELS[n].way
    -- Once: a step, undo, and everything has to be where it was
    if n == 1 and i == 0 then
        undo = undo or { at = hero.pos, t = 0 }
        undo.t += 1
        if undo.t == 1 then
            rest = 0.5
            return KEYS.R
        elseif undo.t == 2 then
            if dist(undo.at, hero.pos) < 1 then fail("the first step went nowhere") end
            rest = 0.3
            return { undo = true }
        elseif dist(undo.at, hero.pos) > 0.05 then
            fail("undo did not bring the figure back")
        end
    end
    i += 1
    local key = way:sub(i, i)
    if key == "" then
        if i > #way + 4 then fail(`level '{LEVELS[n].name}': the way ended, but it is not solved`) end
        rest = 0.3
        return {}
    end
    rest = 0.45
    return KEYS[key]
end
