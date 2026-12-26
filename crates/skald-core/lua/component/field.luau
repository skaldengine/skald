local F = {}

local HAVE = { ["nil"] = "nothing", boolean = "true or false", number = "a number", string = "a text",
    vector = "a vector", table = "a table", ["function"] = "a function", userdata = "an object", thread = "a flow" }
local WANT = { number = "number", text = "string", yes_no = "boolean", ["function"] = "function" }
local SAY = { number = "a number", text = "a text", yes_no = "true or false", ["function"] = "a function" }

local function numbers(v, least, most)
    if type(v) ~= "table" or #v < least or #v > most then return false end
    for _, x in v do
        if type(x) ~= "number" then return false end
    end
    return true
end
local function wrong(where, want, v) error(`{where} has to be {want}, not {HAVE[type(v)] or type(v)}`, 0) end
local function object(e, v, where)
    if type(v) == "userdata" then return v end
    if type(v) ~= "string" then wrong(where, "an object or its name", v) end
    if not e then return v end
    local found, problem = _objects.near(e, v)
    if not found then error(`{where}: {problem}`, 0) end
    return found
end

function F.read(e, field, v, where)
    local want = field.want
    if type(want) == "table" then
        if want.choice then
            if table.find(want.choice, v) then return v end
            error(`{where} is '{tostring(v)}'. There are: {table.concat(want.choice, ", ")}`, 0)
        end
        if want.asset then
            if type(v) ~= "string" then wrong(where, `the name of a file ({want.asset})`, v) end
            return v
        end
        if type(v) ~= "table" then wrong(where, "a table", v) end
        return v
    end
    if WANT[want] then
        if type(v) ~= WANT[want] then wrong(where, SAY[want], v) end
        return v
    elseif want == "vector" then
        if type(v) == "vector" then return v end
        if not numbers(v, 2, 3) then wrong(where, "a vector like v3(0, 1, 0)", v) end
        return v3(v[1], v[2], v[3])
    elseif want == "color" then
        if type(v) == "vector" then return { v.x, v.y, v.z } end
        if not numbers(v, 3, 4) then wrong(where, "a colour like { 1, 0.5, 0 }", v) end
        return v
    elseif want == "list" then
        return if type(v) == "table" then v else { v }
    elseif want == "table" then
        if type(v) ~= "table" then wrong(where, "a table", v) end
        return v
    elseif want == "object" then
        return object(e, v, where)
    elseif want == "objects" then
        local all = {}
        for i, one in if type(v) == "table" then v else { v } do
            all[i] = object(e, one, where)
        end
        return all
    end
    return v
end

local function copied(v) return if type(v) == "table" then table.clone(v) else v end

function F.default(e, field, where)
    if field.default ~= nil then return F.read(e, field, copied(field.default), where) end
    return field.call
end

function F.all(e, kind, raw, at, partly)
    local out = {}
    for name, field in kind.fields do
        local v = raw[name]
        if v ~= nil then
            out[name] = F.read(e, field, copied(v), `{at}.{name}`)
        elseif field.must and not partly then
            error(`{at} needs '{name}'`, 0)
        else
            out[name] = F.default(e, field, `{at}.{name}`)
        end
    end
    for name in raw do
        if name == "active" then
            if type(raw.active) ~= "boolean" then wrong(`{at}.active`, "true or false", raw.active) end
        elseif not kind.fields[name] then
            error(`{at}: {_objects.unknown(kind.long, tostring(name))}`, 0)
        end
    end
    return out
end

function F.table(kind, raw, at)
    local main = kind.info.main
    if raw == true and main and kind.fields[main].want == "yes_no" then return { [main] = true } end
    if raw == true or raw == nil then return {} end
    if type(raw) ~= "table" or main and #raw > 0 then
        if main then return { [main] = raw } end
        wrong(at, "a table with its values, or true", raw)
    end
    return raw
end

return F
