local S = {}
local all, each = {}, {}

function S.get(key, who)
    if who == nil then return all[key] or 0 end
    return each[key] and each[key][who] or 0
end
function S.add(key, n, who)
    n = n or 1
    all[key] = (all[key] or 0) + n
    if who ~= nil then
        each[key] = each[key] or {}
        each[key][who] = (each[key][who] or 0) + n
    end
    local v = S.get(key, who)
    emit("score", { key = key, value = v, change = n, who = who })
    return v
end
function S.set(key, n, who) return S.add(key, n - S.get(key, who), who) end
local function label(w)
    local called = function(e) return if e.alive then e.name else "" end
    if type(w) == "table" then return tostring(w.n or w.name or (w.e and called(w.e)) or "") end
    return if type(w) == "userdata" then called(w) else tostring(w)
end
function S.table(key, order)
    local out = {}
    for w, v in each[key] or {} do
        table.insert(out, { who = w, value = v })
    end
    table.sort(out, function(a, b)
        if a.value == b.value then return label(a.who) < label(b.who) end
        if order == "low" then return a.value < b.value end
        return a.value > b.value
    end)
    return out
end
function S.record(key) return store._best and store._best[key] end
function S.best(key, value, order)
    local list = store._best or {}
    local old = list[key]
    if old and (if order == "low" then value >= old else value <= old) then return false end
    list[key] = value
    store._best = list
    return true
end
function S.time(secs, digits)
    local m = math.floor(secs / 60)
    local d = digits or 2
    local rest = secs - m * 60
    local p = 10 ^ d
    rest = math.floor(rest * p + 1e-6) / p
    return string.format(if d > 0 then `%d:%0{3 + d}.{d}f` else "%d:%02.0f", m, rest)
end

local Clock = {}
Clock.__index = function(c, k)
    if k == "secs" then return c.sum + (if c.from then time.now - c.from else 0) end
    if k == "text" then return S.time(c.secs) end
    return Clock[k]
end
local clocks = {}
function S.clock(name)
    clocks[name] = clocks[name] or setmetatable({ sum = 0, laps = {} }, Clock)
    return clocks[name]
end
function Clock:start()
    if not self.from then self.from = time.now end
end
function Clock:stop()
    self.sum = self.secs
    self.from = nil
    return self.sum
end
function Clock:reset()
    self.sum, self.laps = 0, {}
    if self.from then self.from = time.now end
end
function Clock:lap()
    local before = 0
    for _, l in self.laps do
        before += l
    end
    local l = self.secs - before
    table.insert(self.laps, l)
    return l
end

return S
