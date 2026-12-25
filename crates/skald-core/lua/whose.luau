local W = { now = "" }

function W.get(key, name)
    if name == "" then return store[key] end
    local all = store._others
    return all and all[name] and all[name][key]
end
function W.put(key, name, v)
    if name == "" then
        store[key] = v
        return
    end
    local all = store._others or {}
    local one = all[name] or {}
    one[key] = v
    all[name] = one
    store._others = all
end
function W.as(name, f, ...)
    local was = W.now
    W.now = name
    local out = table.pack(pcall(f, ...))
    W.now = was
    if not out[1] then error(out[2], 0) end
    return table.unpack(out, 2, out.n)
end
function W.of(_e) return "" end
function W.shared() return false end
function W.figure(_name)
    local p = require("skald/who").all()[1]
    return p and p.e
end

function W.each(key, make)
    local all = {}
    return function(write, name)
        name = name or W.now
        if not all[name] then all[name] = make(W.get(key, name)) end
        if write then W.put(key, name, all[name]) end
        return all[name]
    end, function(name, v)
        all[name] = v
        W.put(key, name, v)
    end
end

return W
