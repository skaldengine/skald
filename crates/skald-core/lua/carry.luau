local logic = require("skald/logic")
local whose = require("skald/whose")
local M = { pack = nil }

local function pack()
    if not M.pack and #_story("item") > 0 then logic.wake("has") end
    return M.pack
end

function M.count(who, item)
    local name, p = whose.of(who), pack()
    if p then return whose.as(name, p.count, item) end
    local all = whose.get("carried", name)
    return all and all[item] or 0
end
function M.has(who, item, n) return M.count(who, item) >= (n or 1) end
function M.give(who, item, n)
    n = n or 1
    local name, p = whose.of(who), pack()
    if p then return (whose.as(name, p.give, item, n)) end
    local all = table.clone(whose.get("carried", name) or {})
    all[item] = (all[item] or 0) + n
    whose.put("carried", name, all)
    return n
end

return M
