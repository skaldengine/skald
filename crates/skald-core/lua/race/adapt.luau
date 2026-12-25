local A = {}
local OPTIONS = {
    start = 0.6, least = 0.15, most = 1.05,
    place = 2,
    rate = 0.03, step = 0.12,
    name = "level",
    band = 0,
}
local rules = OPTIONS

function A.start(o)
    rules = table.clone(OPTIONS)
    for k, v in o or {} do
        if OPTIONS[k] == nil then error(`adapt.start has no option '{k}', see racing-game.md`, 2) end
        rules[k] = v
    end
end
local function key() return "adapt/" .. rules.name end
function A.level() return store[key()] or rules.start end
function A.reset() store[key()] = nil end

function A.learn(results, who)
    local own, others = nil, {}
    for _, r in results do
        if r.car == who then own = r elseif r.best then table.insert(others, r.best) end
    end
    if not own or #others == 0 then return A.level(), 0 end
    table.sort(others)
    local i = clamp(rules.place, 1, #others + 1)
    local before, after = others[i - 1] or others[1] * 0.995, others[i] or others[#others] * 1.01
    local want = (before + after) * 0.5
    local faster = if own.best then (want / own.best - 1) * 100 else -4
    local now = clamp(A.level() + clamp(faster * rules.rate, -rules.step, rules.step), rules.least, rules.most)
    store[key()] = now
    return now, faster
end

local base, since = {}, 0
function A.watch(race, dt)
    if rules.band <= 0 or race.state ~= "racing" then
        if next(base) and race.state ~= "racing" then base = {} end
        return
    end
    since += dt
    if since < 1 then return end
    since = 0
    local me = race.player
    if not (me and me.alive) then return end
    for _, p in race.order() do
        local c = p.car.car
        local d = c.driver
        if not d or p.done or p.car == me then continue end
        base[p.car] = base[p.car] or d.level
        local gap = c.total - me.car.total
        local far = clamp((math.abs(gap) - 60) / 140, 0, 1) * math.sign(gap)
        d.level = clamp(base[p.car] - far * rules.band, 0, 1.1)
        c.driver = d
    end
end
return A
