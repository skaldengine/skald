local P = {}

function P.all()
    local out = {}
    for n = 1, cam.views do
        local x, y, w, h = ui:view(n)
        out[n] = { n = n, cam = cam:view(n), x = x, y = y, w = w, h = h }
    end
    return out
end
function P.inside(n, f)
    local x, y, w, h = ui:view(n)
    local v = { n = n, cam = cam:view(n), x = x, y = y, w = w, h = h }
    if cam.views == 1 then return f(v) end
    ui:clip(x, y, w, h)
    f(v)
    ui:pop()
end
function P.each(f)
    for n = 1, cam.views do
        P.inside(n, f)
    end
end
function P.narrowest()
    local w = ui.width
    if cam.views == 1 then return w end
    for _, v in P.all() do
        w = math.min(w, v.w)
    end
    return w
end

return P
