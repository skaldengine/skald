
type Edit = { startLine: number, startColumn: number, endLine: number, endColumn: number, newText: string }

local HOOKS = {
    tick = { "number" },
    touched = { "Object?", "any" },
}
local LISTENS = "(.?)%f[%w_]([%w_]+)%s*%(%s*[\"']([^\"']+)[\"']%s*,%s*function%s*%(%s*[%a_][%w_]*()%s*%)"
local FUNCTION = "^function%s+[%a_][%w_]*():([%a_][%w_]*)%s*%(()([^)]*)%)"

local function component(path: string): string?
    path = path:gsub("\\", "/")
    for file, name in COMPONENTS do
        if path:sub(-#file - 1) == "/" .. file then return name end
    end
    return nil
end

local function transformSource(source: string, context: { filePath: string })
    local edits: { Edit }, line = {}, 0
    local own = component(context.filePath)

    local function put(from: number, to: number, text: string)
        table.insert(edits, { startLine = line, startColumn = from, endLine = line, endColumn = to, newText = text })
    end
    local function requires(text: string)
        for at, name in text:gmatch("require%s*%(?%s*[\"']()([%w_][^\"']*)") do
            put(at, at, if name:sub(1, 6) == "skald/" then "@" else "@game/")
        end
    end
    local function listens(text: string)
        for before, word, name, at in text:gmatch(LISTENS) do
            local plain = word == "on" and before ~= "." and before ~= ":"
            if EVENTS[name] and (plain or word == "listen" and before == ":") then put(at, at, ": " .. EVENTS[name]) end
        end
    end
    local function hook(text: string, name: string)
        local colon, word, open, inner = text:match(FUNCTION)
        if not colon then return end
        put(colon, colon + 1, ".")
        put(open, open, "self: " .. name .. (if inner:match("%S") then ", " else ""))
        local kinds, at, nth = HOOKS[word] or {}, open, 0
        for part in (inner .. ","):gmatch("([^,]*),") do
            at += #part
            nth += 1
            if kinds[nth] and part:match("^%s*[%a_][%w_]*%s*$") then put(at, at, ": " .. kinds[nth]) end
            at += 1
        end
    end

    for text in (source .. "\n"):gmatch("(.-)\r?\n") do
        line += 1
        requires(text)
        listens(text)
        if own then hook(text, own) end
    end
    return edits
end

return { transformSource = transformSource }
