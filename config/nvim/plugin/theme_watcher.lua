local theme_link = vim.fn.expand("~/.local/share/themes/current") -- symlink to watch
local last_theme = ""

local function check_theme()
    -- resolve follows the symlink chain and returns the canonical path
    local target = vim.fn.resolve(theme_link)
    if target == "" then
        return
    end
    -- Extract the theme name (last component of the path)
    local theme = target:match("([^/]+)$")
    if theme and theme ~= last_theme then
        vim.schedule(function()
            pcall(vim.cmd, "colorscheme " .. theme)
        end)
        last_theme = theme
    end
end

-- Run once at startup
check_theme()

-- Poll every second (lightweight)
local timer = vim.loop.new_timer()
timer:start(0, 1000, vim.schedule_wrap(check_theme))
