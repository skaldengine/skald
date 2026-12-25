local M = {}

function M.say(x, y, s, o)
    local look = { font = "race", size = o.size, color = o.color, align = o.align, bold = (o.weight or 0) * 0.3 }
    return (ui:label(x, y - o.size, s, look))
end

function M.pane(n, draw)
    local x, y, w, h = ui:view(n)
    if w >= ui.width - 1 and h >= 1079 then return draw(ui.width, 1080) end
    local k = clamp(math.min(w / 1400, h / 1080), 0.62, 1)
    ui:push({ x = x, y = y, scale = k })
    draw(w / k, h / k)
    ui:pop()
end

return M
