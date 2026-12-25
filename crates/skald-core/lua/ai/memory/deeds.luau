local P = require("skald/parts")
local D = {}
local may = P.may

local KEYS = { worth = may("number"), spreads = may("number"), fades = may("number"), fine = may("number") }
local USUAL = { worth = -0.3, spreads = 0.6, fades = 4, fine = 20 }
local BUILT_IN = {
    theft = { worth = -0.4, spreads = 0.7, fades = 4, fine = 40 },
    assault = { worth = -0.6, spreads = 0.8, fades = 8, fine = 100 },
    murder = { worth = -1.2, spreads = 1, fades = 40, fine = 1000 },
    trespass = { worth = -0.15, spreads = 0.3, fades = 1, fine = 10 },
    help = { worth = 0.3, spreads = 0.5, fades = 6, fine = 0 },
    gift = { worth = 0.2, spreads = 0.3, fades = 5, fine = 0 },
    defence = { worth = 0.25, spreads = 0.7, fades = 10, fine = 0 },
}
local all

function D.all()
    if all then return all end
    all = table.clone(BUILT_IN)
    local ok, raw = pcall(data, "people")
    if not ok then
        if not string.find(tostring(raw), "is missing", 1, true) then error(raw, 0) end
        return all
    end
    local o = P.options({ keys = { deed = may("table") } }, raw, "people.toml")
    for name, d in o.deed or {} do
        local where = `people.toml: [deed.{name}]`
        if type(d) ~= "table" then error(`{where} has to be a table`, 0) end
        local new = table.clone(all[name] or USUAL)
        for k, v in P.options({ keys = KEYS }, d, where) do
            new[k] = v
        end
        if new.fades <= 0 then error(`{where}: fades has to be more than 0 days`, 0) end
        all[name] = new
    end
    return all
end

function D.get(name, crime)
    local d = D.all()[name]
    if d then return d end
    if crime then return USUAL end
    local names = {}
    for n in D.all() do
        table.insert(names, n)
    end
    table.sort(names)
    error(`there is no deed '{name}'. Add [deed.{name}] to people.toml. There are: {table.concat(names, ", ")}`, 0)
end

return D
