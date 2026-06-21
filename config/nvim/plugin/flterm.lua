-- flterm.lua
-- Remap leaving 'terminal mode' to double tap esc
vim.keymap.set("t", "<C-c><C-c>", "<c-\\><c-n>")

local state = {
    floating = {
        buf = -1,
        win = -1,
    },
}

local function open_floating_terminal(opts)
    opts = opts or {}
    local width = opts.width or math.floor(vim.o.columns * 0.8)
    local height = opts.height or math.floor(vim.o.lines * 0.8)

    local row = math.floor((vim.o.lines - height) / 2)
    local col = math.floor((vim.o.columns - width) / 2)

    local buf = nil
    if vim.api.nvim_buf_is_valid(opts.buf) then
        buf = opts.buf
    else
        buf = vim.api.nvim_create_buf(false, true)
    end
    if not buf then
        error("Failed to create buffer")
    end

    local win = vim.api.nvim_open_win(buf, true, {
        relative = "editor",
        width = width,
        height = height,
        row = row,
        col = col,
        style = "minimal",
        border = "rounded",
    })

    return { buf = buf, win = win }
end

local toggle_terminal = function()
    if not vim.api.nvim_win_is_valid(state.floating.win) then
        state.floating = open_floating_terminal({ buf = state.floating.buf })
        if vim.bo[state.floating.buf].buftype ~= "terminal" then
            vim.cmd.terminal()
            vim.cmd("startinsert!")
        end
    else
        vim.api.nvim_win_hide(state.floating.win)
    end
    vim.cmd("startinsert!")
end

-- Ensure the terminal is open and return its job id
local function ensure_terminal_open()
    toggle_terminal()
    -- Wait a tick for terminal to fully initialise if just created
    vim.wait(10, function()
        return vim.b[state.floating.buf].terminal_job_id ~= nil
    end, 100)
    return vim.b[state.floating.buf].terminal_job_id
end

-- Run current file in the floating terminal
local function run_current_file()
    local filetype = vim.bo.filetype

    local filepath = vim.fn.expand("%:p")
    if filepath == "" then
        vim.notify("Flterm: No file name", vim.log.levels.ERROR)
        return
    end

    -- Ensure file is saved (optional, but recommended)
    if vim.bo.modified then
        vim.cmd("write")
    end

    local job_id = ensure_terminal_open()
    if not job_id then
        vim.notify("Flterm: Failed to get terminal job id", vim.log.levels.ERROR)
        return
    end

    local cmd
    if filetype == "python" then
        cmd = "python3 " .. vim.fn.shellescape(filepath)
    elseif filetype == "lua" then -- lua
        cmd = "lua " .. vim.fn.shellescape(filepath)
    elseif filetype == "cs" then
        cmd = "dotnet run " .. vim.fn.shellescape(filepath)
    end

    -- Send command to terminal
    vim.api.nvim_chan_send(job_id, cmd .. "\n")

    -- Optionally focus the terminal window
    vim.api.nvim_set_current_win(state.floating.win)
end

vim.api.nvim_create_user_command("Flterm", toggle_terminal, {})
vim.api.nvim_create_user_command("FltermRun", run_current_file, {})

vim.api.nvim_set_keymap("n", "<leader>ft", [[:Flterm<CR>]], { noremap = true, silent = true })
vim.api.nvim_set_keymap("n", "<leader>fr", [[:FltermRun<CR>]], { noremap = true, silent = true })
