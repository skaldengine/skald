local M = { NONE = {}, ANY = {} }
local NONE, ANY = M.NONE, M.ANY

local function names(t)
    local out = {}
    for k in t do
        table.insert(out, k)
    end
    table.sort(out)
    return table.concat(out, ", ")
end
local function plain(v)
    if type(v) ~= "table" then return v end
    local out = {}
    for k, x in v do
        out[k] = plain(x)
    end
    return out
end

function M.fill(t, defaults, at, bad, choice)
    local out = {}
    for k, d in defaults do
        if d ~= NONE and d ~= ANY then out[k] = if type(d) == "table" then table.clone(d) else d end
    end
    for k, v in t do
        local d = defaults[k]
        if d == nil then
            bad(`{at}: unknown key '{k}'. Known: {names(defaults)}`)
        elseif d ~= NONE and d ~= ANY and type(v) ~= type(d) then
            bad(`{at}: '{k}' has to be a {type(d)}, not a {type(v)}`)
        elseif choice and choice[k] and not table.find(choice[k], v) then
            bad(`{at}: {k} = "{v}" does not exist. Allowed: {table.concat(choice[k], ", ")}`)
        else
            out[k] = plain(v)
        end
    end
    return out
end

return M
