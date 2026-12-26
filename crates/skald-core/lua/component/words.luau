local PLAIN = {
    "any", "number", "text", "yes_no", "vector", "color", "list", "table", "object", "objects", "function",
}
local FILES = { "model", "sound", "picture", "material", "effect", "character", "anim", "prefab" }
local OF = { number = "number", string = "text", boolean = "yes_no", vector = "vector", ["function"] = "function" }

local word, class = {}, {}
local hollow = setmetatable({}, {})

local function same()
    return hollow
end
local meta = getmetatable(hollow)
local ALL = "index call add sub mul div idiv mod pow unm concat"
for _, name in string.split(ALL, " ") do
    meta[`__{name}`] = same
end
meta.__newindex = function() end
meta.__len = function() return 0 end
meta.__lt = function() return false end
meta.__le = function() return false end
meta.__iter = function() return next, {} end
meta.__tostring = function() return "" end

local function blame(text)
    for level = 2, 6 do
        local file, line = debug.info(level, "sl")
        if file and line and line > 0 and not string.find(file, "component/words", 1, true) then
            error(`{file}:{line}: {text}`, 0)
        end
    end
    error(text, 0)
end
local function want(kind)
    if table.find(FILES, kind) then return { asset = kind } end
    if table.find(PLAIN, kind) then return kind end
    local all = `{table.concat(PLAIN, ", ")}, {table.concat(FILES, ", ")}`
    return blame(`there is no kind '{kind}'. There are: {all}`)
end
local function new(field)
    return setmetatable(field, word)
end
local function asset(kind)
    return function(name) return new({ want = { asset = kind }, default = name }) end
end

function v3(x, y, z) return vector.create(x or 0, y or 0, z or 0) end
function need(kind) return new({ want = want(kind), must = true }) end
function may(kind) return new({ want = want(kind) }) end
function object(path) return new({ want = "object", default = path }) end
function objects(...) return new({ want = "objects", default = { ... } }) end
function one_of(...) return new({ want = { choice = { ... } }, default = (...) }) end
function slider(value, least, most, unit)
    return new({ want = "number", default = value, range = { least = least, most = most, unit = unit } })
end
model, sound = asset("model"), asset("sound")

function component(fields)
    return setmetatable({ _fields = fields or {} }, class)
end
function old_part(old)
    if type(old) ~= "table" or old == hollow then blame("old_part needs the table with the functions of the part") end
    local fields = table.clone(old.keys or {})
    for name, value in fields do
        if type(value) == "table" and getmetatable(value) == nil and next(value) == nil then
            fields[name] = new({ want = "list", default = {} })
        end
    end
    return component(fields)
end
function require()
    return hollow
end

local function plain(name, value)
    local kind = type(value)
    if value == hollow or kind == "function" or kind == "userdata" or kind == "thread" then
        error(`the value of '{name}' is only known while the game runs. Write a fixed value, or need("number")`, 0)
    elseif kind == "vector" then
        local short = function(x) return tonumber(string.format("%.7g", x)) end
        return { short(value.x), short(value.y), short(value.z) }
    elseif kind ~= "table" then
        return value
    end
    local out = {}
    for k, v in value do
        out[k] = plain(name, v)
    end
    return out
end
local function is_color(name, value)
    if not (name:find("colou?r$") or name:find("tint$")) or #value ~= 3 then return false end
    return type(value[1]) == "number" and type(value[2]) == "number" and type(value[3]) == "number"
end
local function field(name, value)
    if value ~= hollow and type(value) == "table" and getmetatable(value) == word then
        return {
            name = name,
            want = value.want,
            must = value.must,
            range = value.range,
            default = plain(name, value.default),
        }
    elseif type(value) == "function" then
        return { name = name, want = "function" }
    end
    local fixed = plain(name, value)
    local kind = OF[type(value)]
    if type(value) == "table" then
        kind = if is_color(name, value) then "color" elseif #value > 0 then "list" else "table"
    end
    return { name = name, want = kind, default = fixed }
end

return function(made)
    if made == hollow or type(made) ~= "table" or getmetatable(made) ~= class then
        error("the file has to end with return and what component({ … }) gave", 0)
    end
    local fields, help = {}, {}
    for name, value in made._fields do
        if type(name) ~= "string" then
            error("component({ … }) needs a name for every value, for example speed = 22", 0)
        end
        table.insert(fields, field(name, value))
    end
    for name, text in rawget(made, "help") or {} do
        help[if name == 1 then "" else name] = text
    end
    return { main = rawget(made, "main"), help = help, fields = fields }
end
