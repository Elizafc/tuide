-- [[ Basic Keymaps ]]
-- Open Netrw
vim.keymap.set("n", "<leader>e", vim.cmd.Ex, { desc = "Open Netrw" })

-- Better movement in wrapped text
vim.keymap.set("n", "j", 'v:count == 0 ? "gj" : "j"', { expr = true, silent = true })
vim.keymap.set("n", "k", 'v:count == 0 ? "gk" : "k"', { expr = true, silent = true })

-- Better 'J' behavior
vim.keymap.set("n", "J", "mzJ`z")

-- Center screen when jumping
vim.keymap.set("n", "n", "nzzzv", { desc = "Go to next instance of a word" })
vim.keymap.set("n", "N", "Nzzzv", { desc = "Go to previous instance of a word" })
vim.keymap.set("n", "<C-d>", "<C-d>zz", { desc = "Go half a page down" })
vim.keymap.set("n", "<C-u>", "<C-u>zz", { desc = "Go half a page up" })

-- Replay last macro
vim.keymap.set("n", "Q", "@q", { desc = "Replay last macro" })

-- Void register delete and paste
vim.keymap.set("x", "<leader>p", [["_dP]], { desc = "Void register paste" })
vim.keymap.set({ "n", "v" }, "<leader>d", [["_d]], { desc = "Void register delete" })
vim.keymap.set("n", "x", '"_x')

-- Make <C-c> work like <Esc>
vim.keymap.set("i", "<C-c>", "<Esc>", { desc = "Make <C-c> work like <Esc>" })
-- Clear highlights on search when pressing <C-c> in normal mode
vim.keymap.set("n", "<C-c>", "<cmd>nohlsearch<CR>", { desc = "Clear highlights on search" })

-- Replace all instances of whatever is under cursor (on line)
vim.keymap.set(
    "n",
    "<leader>s",
    [[:s/\<<C-r><C-w>\>//gI<Left><Left><Left>]],
    { desc = "Replace all instances of whatever is under cursor on this line" }
)

-- Move lines - currently using mini.move
-- vim.keymap.set("n", "<A-j>", ":m .+1<CR>==")
-- vim.keymap.set("n", "<A-k>", ":m .-2<CR>==")
-- vim.keymap.set("v", "<A-j>", ":m '>+1<CR>gv=gv")
-- vim.keymap.set("v", "<A-k>", ":m '<-2<CR>gv=gv")

-- Better indenting in visual mode - currently using mini.move
-- vim.keymap.set("v", "<", "<gv")
-- vim.keymap.set("v", ">", ">gv")

vim.keymap.set("n", "<leader>k", "<cmd>lnext<CR>zz")
vim.keymap.set("n", "<leader>j", "<cmd>lprev<CR>zz")

-- Quickfix list stuff
vim.keymap.set("n", "<leader>cl", ":cclose<CR>", { silent = true })
vim.keymap.set("n", "<leader>co", ":copen<CR>", { silent = true })
vim.keymap.set("n", "<C-j>", "<cmd>cnext<CR>zz")
vim.keymap.set("n", "<C-k>", "<cmd>cprev<CR>zz")
vim.keymap.set("n", "<leader>li", ":checkhealth vim.lsp<CR>", { desc = "LSP Info" })
vim.keymap.set("n", "<leader>q", vim.diagnostic.setloclist, { desc = "Open diagnostic [Q]uickfix list" })
vim.keymap.set("n", "<leader>u", vim.cmd.UndotreeToggle)

-- Exit terminal mode
vim.keymap.set("t", "<Esc><Esc>", "<C-\\><C-n>", { desc = "Exit terminal mode" })

-- Make file executable
vim.keymap.set("n", "<leader>x", "<cmd>!chmod +x %<CR>", { desc = "Make the current file executable", silent = true })

-- Reload without exiting vim
vim.keymap.set("n", "<leader>rl", function()
    vim.cmd("so $MYVIMRC")
    print("Configuration reloaded!")
end, { desc = "Reload configuration without exiting vim" })

-- Quick edit configuration file
vim.keymap.set("n", "<leader>rc", "<cmd>e $MYVIMRC<CR>", { desc = "Go to neovim's configuration file" })

-- Diagnostic Config & Keymaps
vim.diagnostic.config({
    update_in_insert = false,
    severity_sort = true,
    float = { border = "rounded", source = "if_many" },
    underline = { severity = { min = vim.diagnostic.severity.WARN } },

    -- Can switch between these as you prefer
    virtual_text = true, -- Text shows up at the end of the line
    virtual_lines = false, -- Text shows up underneath the line, with virtual lines

    -- Auto open the float, so you can easily read the errors when jumping with `[d` and `]d`
    jump = { float = true },
})
