local F = require("skald/component/field")
local L = require("skald/component/life")
local objects = L.on

return function(M, try, known)
    function M.parts_of(e)
        local out = {}
        for name, c in objects[e] or {} do
            if c._.over then continue end
            local raw = {}
            for field in c._.kind.fields do
                raw[field] = c[field]
            end
            raw.active = c._.active
            out[c._.kind.long] = raw
        end
        return out
    end
    function M.merged(root, all, more)
        for name, raw in more do
            local kind = try(root, known, name)
            if kind.engine then
                if raw == false then _objects.take(root, kind.name) else _objects.give(root, kind.name, raw) end
                continue
            end
            local old = {}
            for _, word in { name, kind.word, kind.long } do
                if all[word] then old = table.clone(try(root, F.table, kind, all[word], kind.word)) end
                all[word] = nil
            end
            if raw == false then continue end
            for key, v in try(root, F.table, kind, raw, kind.word) do
                old[key] = v
            end
            all[kind.long] = old
        end
    end
    function M.copied(list, map, root, more)
        for _, one in list do
            for _, raw in one[2] do
                for field, v in raw do
                    if type(v) == "userdata" then
                        raw[field] = map[v] or v
                    elseif type(v) == "table" then
                        raw[field] = table.clone(v)
                        for k, x in v do
                            if type(x) == "userdata" then raw[field][k] = map[x] or x end
                        end
                    end
                end
            end
            if one[1] == root then M.merged(root, one[2], more) end
        end
        M.wire(list)
    end
end
