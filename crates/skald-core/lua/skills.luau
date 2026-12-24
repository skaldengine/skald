-- Fähigkeiten aus skills.toml. Stand in store.skills: { points = 0, level = { [id] = stufe } }
local logic = require("skald/logic")
local K = {}
local s = store.skills or { points = 0, level = {} }
-- Ein Spielstand kann Fähigkeiten kennen, die es nicht mehr gibt
for id in s.level do
    if not _story("skill", id) then s.level[id] = nil end
end
local function put() store.skills = s end
local function skill(id)
    return _story("skill", id)
        or error(`skills.toml has no skill '{id}'. Available: {table.concat(_story("skill"), ", ")}`, 3)
end

function K.level(id)
    skill(id)
    return s.level[id] or 0
end
function K.points(add)
    if add then
        s.points = math.max(s.points + add, 0)
        put()
        emit("skill_points", { points = s.points, change = add })
    end
    return s.points
end
-- true, oder false und warum: "points", "needs", "full"
function K.can(id)
    local d = skill(id)
    if K.level(id) >= (d.levels or 1) then return false, "full" end
    for _, n in d.needs do
        if K.level(n) == 0 then return false, "needs" end
    end
    if s.points < d.cost then return false, "points" end
    return true
end
function K.learn(id)
    local ok, why = K.can(id)
    if not ok then return false, why end
    s.points -= skill(id).cost
    s.level[id] = K.level(id) + 1
    put()
    emit("skill", { id = id, level = s.level[id] })
    return true
end
function K.stat(name)
    local v = 0
    for id, n in s.level do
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
            name = tr("skill." .. id .. ".name", nil, d.name),
            text = tr("skill." .. id .. ".text", nil, d.text),
            group = d.group,
            icon = d.icon,
            cost = d.cost,
            level = K.level(id),
            levels = d.levels or 1,
            needs = d.needs,
            can = can,
            why = why,
        })
    end
    return out
end
logic.add("skill", K.level)
logic.add("points", K.points)

return K
