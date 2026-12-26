local K = {}
local kinds = {}
local mark = table.freeze({})
local CALLS = { "start", "enable", "tick", "draw", "disable", "removed", "touched" }

local function word() return mark end
local WORDS = { component = function(fields) return { _fields = fields or {} } end }
for _, name in { "need", "may", "object", "objects", "model", "sound", "one_of", "slider" } do
    WORDS[name] = word
end
function WORDS.old_part(old) return require("skald/component/old")(old) end

local function run(info)
    local before = {}
    for name, f in WORDS do
        before[name], _G[name] = rawget(_G, name), f
    end
    local of = _now.of
    local ok, made = pcall(_now.free, _objects.run, info.long)
    _now.of = of
    for name in WORDS do
        _G[name] = before[name]
    end
    if not ok then error(made, 0) end
    if type(made) ~= "table" or type(rawget(made, "_fields")) ~= "table" then
        error(`{info.file}: the file has to end with return and what component(\{ … }) gave`, 0)
    end
    return made
end
local function checked(info, class)
    local fields = {}
    for _, f in info.fields do
        fields[f.name] = f
        if class[f.name] ~= nil then
            error(`{info.file}: '{f.name}' is a key and a function of {info.name} at once. Rename one of them`, 0)
        end
    end
    for _, name in { "listen", "object", "active" } do
        if class[name] ~= nil then
            error(`{info.file}: {info.name} cannot have a function '{name}', every component has one already`, 0)
        end
    end
    for _, name in CALLS do
        if class[name] ~= nil and type(class[name]) ~= "function" then
            error(`{info.file}: {info.name}.{name} has to be a function`, 0)
        end
    end
    for name, value in class._fields do
        if type(value) == "function" and fields[name] then fields[name].call = value end
    end
    local saves = class.saves or {}
    if type(saves) ~= "table" then
        error(`{info.file}: write the names in a list: {info.name}.saves = \{ "fuel" }`, 0)
    end
    for _, name in saves do
        if type(name) ~= "string" then
            error(`{info.file}: {info.name}.saves takes the names of fields as texts, for example \{ "fuel" }`, 0)
        end
    end
    return fields, saves
end
local function fill(kind, info, class)
    local fields, saves = checked(info, class)
    table.clear(kind.class)
    for name, value in class do
        if name ~= "_fields" then kind.class[name] = value end
    end
    kind.fields, kind.saves, kind.info = fields, saves, info
end

function K.of(name)
    local known = kinds[name]
    if known then return known end
    local info, problem = _objects.kind(name)
    if not info then return nil, problem end
    local kind = kinds[info.long]
    if not kind then
        kind = { name = info.name, word = info.word, long = info.long, engine = info.engine, class = {} }
        if info.engine then kind.fields = {} else fill(kind, info, run(info)) end
        if K.dress then K.dress(kind) end
        kinds[info.long] = kind
    end
    kinds[name] = kind
    return kind
end
function K.known(name) return kinds[name] end
function K.renew()
    local done = {}
    for name, kind in kinds do
        if name ~= kind.long or kind.engine then continue end
        local info, problem = _objects.kind(name)
        if not info then error(problem, 0) end
        local class = run(info)
        checked(info, class)
        table.insert(done, { kind = kind, info = info, class = class, old = kind.fields })
    end
    for _, d in done do
        fill(d.kind, d.info, d.class)
        if K.dress then K.dress(d.kind) end
    end
    return done
end

return K
