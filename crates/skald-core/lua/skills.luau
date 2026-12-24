-- Fähigkeiten aus skills.toml. Stand in store.skills: { points = 0, level = { [id] = stufe } }
local logic = require("skald/logic")
local whose = require("skald/whose")
local K = {}
local known = {}
local function skill(id)
    known[id] = known[id] or _story("skill", id)
        or error(`skills.toml has no skill '{id}'. Available: {table.concat(_story("skill"), ", ")}`, 3)
    return known[id]
end
local state, set = whose.each("skills", function(saved)
    local s = saved or { points = 0, level = {} }
    -- Ein Spielstand kann Fähigkeiten kennen, die es nicht mehr gibt
    for id in s.level do
        if not _story("skill", id) then s.level[id] = nil end
    end
    return s
end)
-- Was der Server schickt
K.state, K.set = state, set

function K.name(id) return tr("skill." .. id .. ".name", nil, skill(id).name) end
function K.level(id)
    skill(id)
    return state().level[id] or 0
end
function K.points(add)
    local s = state()
    if add then
        s.points = math.max(s.points + add, 0)
        state(true)
        emit("skill_points", { points = s.points, change = add, whose = whose.now })
    end
    return s.points
end
-- true, oder false und warum: "points", "skill", "level", "full"
function K.can(id)
    local d = skill(id)
    if K.level(id) >= (d.levels or 1) then return false, "full" end
    for _, n in d.needs do
        if K.level(n) == 0 then return false, "skill" end
    end
    if d.from > 0 and require("skald/level").now() < d.from then return false, "level" end
    if state().points < d.cost then return false, "points" end
    return true
end
function K.learn(id)
    local ok, why = K.can(id)
    if not ok then return false, why end
    local s = state()
    s.points -= skill(id).cost
    s.level[id] = K.level(id) + 1
    state(true)
    emit("skill", { id = id, level = s.level[id], whose = whose.now })
    return true
end
-- Alles vergessen, die Punkte kommen zurück
function K.reset()
    local s = state()
    local back = 0
    for id, n in s.level do
        back += skill(id).cost * n
    end
    s.points, s.level = s.points + back, {}
    state(true)
    emit("skill_points", { points = s.points, change = back, whose = whose.now })
    return back
end
function K.stat(name)
    local v = 0
    for id, n in state().level do
        v += (skill(id).stats[name] or 0) * n
    end
    return v
end
function K.list()
    local out = {}
    for _, id in _story("skill") do
        local d = skill(id)
        local can, why = K.can(id)
        table.insert(out, {
            id = id,
            name = K.name(id),
            text = tr("skill." .. id .. ".text", nil, d.text),
            group = d.group,
            icon = d.icon,
            cost = d.cost,
            level = K.level(id),
            levels = d.levels or 1,
            needs = d.needs,
            stats = d.stats,
            from = d.from,
            can = can,
            why = why,
        })
    end
    return out
end
logic.add("skill", K.level)
logic.add("points", K.points)

return K
