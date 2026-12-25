local M = {}

function M.scale() return settings:get("access.subtitle_size") / 100 end

function M.paint(x, base, l, o, a, first, count)
    local step = o.size * (ui:style("subtitle").line or 1.65)
    local high = o.size + (count - 1) * step
    local y = base - high
    local w = ui:size(l.text, o)
    local dim, far = { 0, 0, 0, 0.34 * a }, o.size * 3.4
    ui:rect(x - w / 2 - far * 0.5, y - o.size * 1.9, w + far, high + o.size * 2.6, dim, far * 0.5, far)
    local back = settings:get("access.subtitle_background") / 100
    local named = l.who and l.who ~= "" and settings:get("access.speaker_names")
    if back > 0 then
        local p = o.size * 0.7
        local top = y - p - (if named then o.size * 1.5 else 0)
        ui:rect(x - w / 2 - p * 1.6, top, w + p * 3.2, base + p * 1.1 - top, { 0, 0, 0, back * a }, 4)
    end
    o.alpha, o.first, o.rows = a, first, count
    ui:label(x, y, l.text, o)
    if named then
        local size = ui:style("speaker").size * o.size / ui:style("subtitle").size
        ui:label(x, y - size * 2.1, l.who, { style = "speaker", size = size, color = l.color, align = 0.5, alpha = a })
    end
end

function M.sample(x, base, who, text, a, max, k)
    local size = ui:style("subtitle").size * M.scale() * k
    local o = { style = "subtitle", size = size, max = max, even = true, align = 0.5 }
    M.paint(x, base, { who = who, text = text }, o, a, 1, #ui:rows(text, o))
end

return M
