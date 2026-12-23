-- Einfache Tabellen als kurzer Text für die Leitung und zurück: Zahlen auf Hundertstel, Texte, ja/nein, Vektoren,
-- Listen. Andere Werte sind ein Fehler, denn ein Zustand besteht nur aus solchen.
local W = {}

-- Zeichen mit einer Bedeutung werden zu %xx
local function word(s)
    local t = string.gsub(s, "[%%;=,{}()#]", function(c) return string.format("%%%02x", string.byte(c)) end)
    return t
end
local function plain(s)
    local t = string.gsub(s, "%%(%x%x)", function(h) return string.char(tonumber(h, 16)) end)
    return t
end
local function number(n)
    if n == math.huge then return "~" end
    if n ~= n or n == -math.huge then return "0" end
    local r = math.floor(n * 100 + 0.5) / 100
    return if r == math.floor(r) then string.format("%d", r) else string.format("%.2f", r)
end

local function put(out, v)
    local t = type(v)
    if t == "number" then
        table.insert(out, "#" .. number(v))
    elseif t == "string" then
        table.insert(out, "'" .. word(v))
    elseif t == "boolean" then
        table.insert(out, if v then "+" else "-")
    elseif t == "vector" then
        table.insert(out, `({number(v.x)},{number(v.y)},{number(v.z)})`)
    elseif t == "table" then
        -- Feste Reihenfolge, damit derselbe Stand derselbe Text ist
        local keys = {}
        for k in v do
            table.insert(keys, k)
        end
        table.sort(keys, function(a, b)
            if type(a) ~= type(b) then return type(a) == "number" end
            return a < b
        end)
        table.insert(out, "{")
        for _, k in keys do
            table.insert(out, if type(k) == "number" then `#{number(k)}=` else `{word(k)}=`)
            put(out, v[k])
            table.insert(out, ";")
        end
        table.insert(out, "}")
    else
        error(`the state of a match may only hold numbers, texts, yes/no, vectors and tables, not a {t}`, 0)
    end
end
function W.pack(v)
    local out = {}
    put(out, v)
    return table.concat(out)
end

local function value(s, at)
    local c = string.sub(s, at, at)
    if c == "+" or c == "-" then return c == "+", at + 1 end
    if c == "#" or c == "'" then
        local stop = string.find(s, "[;}]", at) or #s + 1
        local t = string.sub(s, at + 1, stop - 1)
        if c == "'" then return plain(t), stop end
        return if t == "~" then math.huge else tonumber(t) or 0, stop
    end
    if c == "(" then
        local stop = string.find(s, ")", at, true) or #s
        local x, y, z = string.match(string.sub(s, at + 1, stop - 1), "([^,]+),([^,]+),([^,]+)")
        return v3(tonumber(x) or 0, tonumber(y) or 0, tonumber(z) or 0), stop + 1
    end
    local t = {}
    at += 1
    while at <= #s and string.sub(s, at, at) ~= "}" do
        local eq = string.find(s, "=", at, true)
        if not eq then break end
        local k = string.sub(s, at, eq - 1)
        local v
        v, at = value(s, eq + 1)
        t[if string.sub(k, 1, 1) == "#" then tonumber(string.sub(k, 2)) or 0 else plain(k)] = v
        at += 1
    end
    return t, at + 1
end
function W.unpack(s) return (value(s, 1)) end

return W
